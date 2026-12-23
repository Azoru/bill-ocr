//! Queue bất đồng bộ giới hạn đồng thời, rate limit, cancellation và permit cho OCR request. Crate liên quan: `ocr`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::{
    collections::VecDeque,
    future::Future,
    pin::Pin,
    sync::{Arc, Mutex},
    time::Duration,
};

use tokio::sync::{Notify, oneshot};
use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::{DeepInfraError, OcrDocument};

// Hằng `WINDOW` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
// Usage: đọc `WINDOW` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
const WINDOW: Duration = Duration::from_secs(60);

/// Kiểu `QueueConfig` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `QueueConfig` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueueConfig {
    max_concurrent_requests: usize,
    requests_per_minute: usize,
}

// Khối `impl` liên kết hành vi của `QueueConfig` với các trait hoặc method được khai báo bên trong.
impl QueueConfig {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    /// Hàm `max_concurrent_requests` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `max_concurrent_requests` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn max_concurrent_requests(&self) -> usize {
        self.max_concurrent_requests
    }
    /// Hàm `requests_per_minute` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `requests_per_minute` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn requests_per_minute(&self) -> usize {
        self.requests_per_minute
    }
}

/// Enum `OcrQueueError` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `OcrQueueError` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug)]
pub enum OcrQueueError {
    InvalidConfig(&'static str),
    Cancelled,
    Task(String),
    Backend(DeepInfraError),
}

// Khối `impl` liên kết hành vi của `std` với các trait hoặc method được khai báo bên trong.
impl std::fmt::Display for OcrQueueError {
    // Hàm `fmt` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `fmt` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Khối `impl` liên kết hành vi của `std` với các trait hoặc method được khai báo bên trong.
impl std::error::Error for OcrQueueError {}

// Kiểu `Cancellation` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `Cancellation` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug)]
struct Cancellation {
    cancelled: std::sync::atomic::AtomicBool,
    changed: Notify,
}

// Khối `impl` liên kết hành vi của `Cancellation` với các trait hoặc method được khai báo bên trong.
impl Cancellation {
    // Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn new() -> Self {
        Self {
            cancelled: std::sync::atomic::AtomicBool::new(false),
            changed: Notify::new(),
        }
    }

    // Hàm `cancel` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `cancel` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn cancel(&self) {
        self.cancelled
            .store(true, std::sync::atomic::Ordering::Release);
        self.changed.notify_waiters();
    }

    // Hàm `cancelled` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `cancelled` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    async fn cancelled(&self) {
        loop {
            let notified = self.changed.notified();
            if self.is_cancelled() {
                return;
            }
            notified.await;
        }
    }

    // Hàm `is_cancelled` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `is_cancelled` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn is_cancelled(&self) -> bool {
        self.cancelled.load(std::sync::atomic::Ordering::Acquire)
    }
}

/// Kiểu `CancellationToken` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `CancellationToken` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug)]
pub struct CancellationToken(Arc<Cancellation>);

// Khối `impl` liên kết hành vi của `CancellationToken` với các trait hoặc method được khai báo bên trong.
impl CancellationToken {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new() -> Self {
        Self(Arc::new(Cancellation::new()))
    }

    /// Hàm `cancel` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `cancel` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn cancel(&self) {
        self.0.cancel();
    }

    /// Hàm `is_cancelled` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `is_cancelled` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn is_cancelled(&self) -> bool {
        self.0.is_cancelled()
    }

    /// Hàm `cancelled` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `cancelled` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) async fn cancelled(&self) {
        self.0.cancelled().await;
    }
}

// Khối `impl` liên kết hành vi của `CancellationToken` với các trait hoặc method được khai báo bên trong.
impl Default for CancellationToken {
    // Hàm `default` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `default` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn default() -> Self {
        Self::new()
    }
}

/// Kiểu `RequestPermit` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `RequestPermit` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone)]
pub struct RequestPermit {
    limiter: Arc<RateLimiter>,
    cancellation: Arc<Cancellation>,
}

// Khối `impl` liên kết hành vi của `RequestPermit` với các trait hoặc method được khai báo bên trong.
impl RequestPermit {
    /// Hàm `acquire` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `acquire` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub async fn acquire(&self) -> Result<(), OcrQueueError> {
        self.limiter.acquire(&self.cancellation).await
    }
}

// Alias `OcrTask` đặt tên miền cho một kiểu kỹ thuật để các hàm trong module dễ đọc và nhất quán hơn.
// Usage: dùng `OcrTask` thay cho kiểu nền trong chữ ký hàm và các cấu trúc dữ liệu liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
type OcrTask = Pin<Box<dyn Future<Output = Result<OcrDocument, DeepInfraError>> + Send>>;

// Kiểu `RateLimiter` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `RateLimiter` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct RateLimiter {
    state: Mutex<(usize, VecDeque<Instant>)>,
    changed: Notify,
}

// Khối `impl` liên kết hành vi của `RateLimiter` với các trait hoặc method được khai báo bên trong.
impl RateLimiter {
    // Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn new(requests_per_minute: usize) -> Self {
        Self {
            state: Mutex::new((requests_per_minute, VecDeque::new())),
            changed: Notify::new(),
        }
    }

    // Hàm `acquire` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `acquire` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    async fn acquire(&self, cancellation: &Cancellation) -> Result<(), OcrQueueError> {
        loop {
            if cancellation.is_cancelled() {
                return Err(OcrQueueError::Cancelled);
            }
            let notified = self.changed.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            let wait = {
                let mut state = self.state.lock().expect("rate limiter lock poisoned");
                let (limit, started) = &mut *state;
                let now = Instant::now();
                while started
                    .front()
                    .is_some_and(|time| now.duration_since(*time) >= WINDOW)
                {
                    started.pop_front();
                }
                if started.len() < *limit {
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
                () = &mut notified => {}
                () = cancellation.cancelled() => return Err(OcrQueueError::Cancelled),
            }
        }
    }
}

// Kiểu `OcrTaskInner` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `OcrTaskInner` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct OcrTaskInner {
    cancellation: Arc<Cancellation>,
    join: JoinHandle<()>,
    receiver: oneshot::Receiver<Result<OcrDocument, OcrQueueError>>,
}

/// Kiểu `OcrTaskHandle` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrTaskHandle` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub struct OcrTaskHandle {
    inner: Option<OcrTaskInner>,
}

// Khối `impl` liên kết hành vi của `OcrTaskHandle` với các trait hoặc method được khai báo bên trong.
impl OcrTaskHandle {
    /// Hàm `cancel` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `cancel` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Khối `impl` liên kết hành vi của `OcrTaskHandle` với các trait hoặc method được khai báo bên trong.
impl Drop for OcrTaskHandle {
    // Hàm `drop` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `drop` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn drop(&mut self) {
        if let Some(inner) = &self.inner {
            inner.cancellation.cancel();
            inner.join.abort();
        }
    }
}

// Khối `impl` liên kết hành vi của `OcrTaskHandle` với các trait hoặc method được khai báo bên trong.
impl Future for OcrTaskHandle {
    // Alias `Output` đặt tên miền cho một kiểu kỹ thuật để các hàm trong module dễ đọc và nhất quán hơn.
    // Usage: dùng `Output` thay cho kiểu nền trong chữ ký hàm và các cấu trúc dữ liệu liên quan.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    type Output = Result<OcrDocument, OcrQueueError>;

    // Hàm `poll` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `poll` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Kiểu `Admission` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `Admission` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct Admission {
    state: Mutex<(usize, usize)>,
    changed: Notify,
}

// Kiểu `Slot` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `Slot` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct Slot(Arc<Admission>);

// Khối `impl` liên kết hành vi của `Slot` với các trait hoặc method được khai báo bên trong.
impl Drop for Slot {
    // Hàm `drop` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `drop` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn drop(&mut self) {
        self.0.state.lock().expect("admission lock poisoned").1 -= 1;
        self.0.changed.notify_waiters();
    }
}

// Khối `impl` liên kết hành vi của `Admission` với các trait hoặc method được khai báo bên trong.
impl Admission {
    // Hàm `acquire` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `acquire` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    async fn acquire(self: &Arc<Self>) -> Slot {
        loop {
            let notified = self.changed.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            {
                let mut state = self.state.lock().expect("admission lock poisoned");
                if state.1 < state.0 {
                    state.1 += 1;
                    return Slot(Arc::clone(self));
                }
            }
            notified.await;
        }
    }
}

/// Kiểu `OcrQueue` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrQueue` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub struct OcrQueue {
    slots: Arc<Admission>,
    limiter: Arc<RateLimiter>,
}

// Khối `impl` liên kết hành vi của `OcrQueue` với các trait hoặc method được khai báo bên trong.
impl OcrQueue {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new(config: QueueConfig) -> Self {
        Self {
            slots: Arc::new(Admission {
                state: Mutex::new((config.max_concurrent_requests, 0)),
                changed: Notify::new(),
            }),
            limiter: Arc::new(RateLimiter::new(config.requests_per_minute)),
        }
    }

    /// Hàm `update_config` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `update_config` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn update_config(&self, config: QueueConfig) {
        self.slots.state.lock().expect("admission lock poisoned").0 = config.max_concurrent_requests;
        self.limiter.state.lock().expect("rate limiter lock poisoned").0 = config.requests_per_minute;
        self.slots.changed.notify_waiters();
        self.limiter.changed.notify_waiters();
    }

    /// Hàm `submit` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `submit` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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
                let _slot = slots.acquire().await;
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
