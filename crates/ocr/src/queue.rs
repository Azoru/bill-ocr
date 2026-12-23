use std::{
    collections::VecDeque,
    future::Future,
    pin::Pin,
    sync::Arc,
    time::{Duration, Instant},
};

use tokio::sync::{Mutex, Notify, Semaphore, oneshot};
use tokio::task::JoinHandle;

use crate::{DeepInfraError, OcrDocument};

const WINDOW: Duration = Duration::from_secs(60);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueueConfig {
    max_concurrent_requests: usize,
    requests_per_minute: usize,
}

impl QueueConfig {
    pub fn new(
        max_concurrent_requests: usize,
        requests_per_minute: usize,
    ) -> Result<Self, OcrQueueError> {
        if max_concurrent_requests == 0 {
            return Err(OcrQueueError::InvalidConfig(
                "max_concurrent_requests must be at least 1",
            ));
        }
        if requests_per_minute == 0 {
            return Err(OcrQueueError::InvalidConfig(
                "requests_per_minute must be at least 1",
            ));
        }
        Ok(Self {
            max_concurrent_requests,
            requests_per_minute,
        })
    }

    pub fn max_concurrent_requests(&self) -> usize {
        self.max_concurrent_requests
    }
    pub fn requests_per_minute(&self) -> usize {
        self.requests_per_minute
    }
}

#[derive(Debug)]
pub enum OcrQueueError {
    InvalidConfig(&'static str),
    Cancelled,
    Task(String),
    Backend(DeepInfraError),
}

impl std::fmt::Display for OcrQueueError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidConfig(message) => {
                write!(formatter, "invalid OCR queue config: {message}")
            }
            Self::Cancelled => formatter.write_str("OCR queue task was cancelled"),
            Self::Task(message) => write!(formatter, "OCR queue task failed: {message}"),
            Self::Backend(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for OcrQueueError {}

#[derive(Debug)]
struct Cancellation {
    cancelled: std::sync::atomic::AtomicBool,
    changed: Notify,
}

impl Cancellation {
    fn new() -> Self {
        Self {
            cancelled: std::sync::atomic::AtomicBool::new(false),
            changed: Notify::new(),
        }
    }

    fn cancel(&self) {
        self.cancelled
            .store(true, std::sync::atomic::Ordering::Release);
        self.changed.notify_waiters();
    }

    async fn cancelled(&self) {
        loop {
            let notified = self.changed.notified();
            if self.is_cancelled() {
                return;
            }
            notified.await;
        }
    }

    fn is_cancelled(&self) -> bool {
        self.cancelled.load(std::sync::atomic::Ordering::Acquire)
    }
}

#[derive(Clone, Debug)]
pub struct CancellationToken(Arc<Cancellation>);

impl CancellationToken {
    pub fn new() -> Self {
        Self(Arc::new(Cancellation::new()))
    }

    pub fn cancel(&self) {
        self.0.cancel();
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.is_cancelled()
    }

    pub(crate) async fn cancelled(&self) {
        self.0.cancelled().await;
    }
}

impl Default for CancellationToken {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone)]
pub struct RequestPermit {
    limiter: Arc<RateLimiter>,
    cancellation: Arc<Cancellation>,
}

impl RequestPermit {
    pub async fn acquire(&self) -> Result<(), OcrQueueError> {
        self.limiter.acquire(&self.cancellation).await
    }
}

type OcrTask = Pin<Box<dyn Future<Output = Result<OcrDocument, DeepInfraError>> + Send>>;

struct RateLimiter {
    requests_per_minute: usize,
    started: Mutex<VecDeque<Instant>>,
    changed: Notify,
}

impl RateLimiter {
    fn new(requests_per_minute: usize) -> Self {
        Self {
            requests_per_minute,
            started: Mutex::new(VecDeque::new()),
            changed: Notify::new(),
        }
    }

    async fn acquire(&self, cancellation: &Cancellation) -> Result<(), OcrQueueError> {
        loop {
            if cancellation.is_cancelled() {
                return Err(OcrQueueError::Cancelled);
            }
            let wait = {
                let mut started = self.started.lock().await;
                let now = Instant::now();
                while started
                    .front()
                    .is_some_and(|time| now.duration_since(*time) >= WINDOW)
                {
                    started.pop_front();
                }
                if started.len() < self.requests_per_minute {
                    started.push_back(now);
                    None
                } else {
                    Some(WINDOW.saturating_sub(
                        now.duration_since(*started.front().expect("quota is full")),
                    ))
                }
            };
            let Some(wait) = wait else {
                return Ok(());
            };
            tokio::select! {
                () = tokio::time::sleep(wait) => {}
                () = self.changed.notified() => {}
                () = cancellation.cancelled() => return Err(OcrQueueError::Cancelled),
            }
        }
    }
}

struct OcrTaskInner {
    cancellation: Arc<Cancellation>,
    join: JoinHandle<()>,
    receiver: oneshot::Receiver<Result<OcrDocument, OcrQueueError>>,
}

pub struct OcrTaskHandle {
    inner: Option<OcrTaskInner>,
}

impl OcrTaskHandle {
    pub fn cancel(&self) {
        self.inner
            .as_ref()
            .expect("task handle already consumed")
            .cancellation
            .cancel();
        self.inner
            .as_ref()
            .expect("task handle already consumed")
            .join
            .abort();
    }
}

impl Future for OcrTaskHandle {
    type Output = Result<OcrDocument, OcrQueueError>;

    fn poll(
        mut self: Pin<&mut Self>,
        context: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        let inner = self
            .inner
            .as_mut()
            .expect("task handle polled after completion");
        match Pin::new(&mut inner.receiver).poll(context) {
            std::task::Poll::Ready(Ok(result)) => {
                self.inner.take();
                std::task::Poll::Ready(result)
            }
            std::task::Poll::Ready(Err(_)) => {
                self.inner.take();
                std::task::Poll::Ready(Err(OcrQueueError::Cancelled))
            }
            std::task::Poll::Pending => std::task::Poll::Pending,
        }
    }
}

pub struct OcrQueue {
    slots: Arc<Semaphore>,
    limiter: Arc<RateLimiter>,
}

impl OcrQueue {
    pub fn new(config: QueueConfig) -> Self {
        Self {
            slots: Arc::new(Semaphore::new(config.max_concurrent_requests)),
            limiter: Arc::new(RateLimiter::new(config.requests_per_minute)),
        }
    }

    pub fn submit<F, Fut>(&self, task: F) -> Result<OcrTaskHandle, OcrQueueError>
    where
        F: FnOnce(CancellationToken, RequestPermit) -> Fut + Send + 'static,
        Fut: Future<Output = Result<OcrDocument, DeepInfraError>> + Send + 'static,
    {
        let cancellation = Arc::new(Cancellation::new());
        let token = CancellationToken(Arc::clone(&cancellation));
        let slots = Arc::clone(&self.slots);
        let limiter = Arc::clone(&self.limiter);
        let (sender, receiver) = oneshot::channel();
        let permit = RequestPermit {
            limiter: Arc::clone(&limiter),
            cancellation: Arc::clone(&cancellation),
        };
        let task: OcrTask = Box::pin(task(token, permit));
        let task_cancellation = Arc::clone(&cancellation);
        let join = tokio::spawn(async move {
            let result = async {
                let _slot = slots
                    .acquire_owned()
                    .await
                    .map_err(|_| OcrQueueError::Cancelled)?;
                if task_cancellation.is_cancelled() {
                    return Err(OcrQueueError::Cancelled);
                }
                task.await.map_err(OcrQueueError::Backend)
            }
            .await;
            let _ = sender.send(result);
        });
        Ok(OcrTaskHandle {
            inner: Some(OcrTaskInner {
                cancellation,
                join,
                receiver,
            }),
        })
    }
}
