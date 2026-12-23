use std::{sync::Arc, time::Duration};

use ocr::{DeepInfraError, OcrDocument, OcrQueue, OcrQueueError, OcrTaskHandle, QueueConfig};
use tokio::sync::{mpsc, oneshot};

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
        .unwrap()
}

fn document() -> OcrDocument {
    serde_json::from_value(serde_json::json!({
        "document_metadata": {
            "title": null, "issued_date": null, "issuer_name": null,
            "has_national_header": false, "national_header": null,
            "has_national_motto": false, "national_motto": null
        },
        "pages": [{"page_index": 0, "width": 1, "height": 1}],
        "tables": [],
        "footer": {"key_value_pairs": [], "signature_regions": [], "text_regions": []}
    }))
    .unwrap()
}

fn blocked_job(
    queue: &OcrQueue,
    name: &'static str,
    started: mpsc::UnboundedSender<&'static str>,
) -> (OcrTaskHandle, oneshot::Sender<()>) {
    let (release, released) = oneshot::channel();
    let task = queue
        .submit(move |_, _| async move {
            started.send(name).unwrap();
            released.await.map_err(|_| DeepInfraError::Cancelled)?;
            Ok(document())
        })
        .unwrap();
    (task, release)
}

async fn next_started(receiver: &mut mpsc::UnboundedReceiver<&'static str>) -> &'static str {
    tokio::time::timeout(Duration::from_secs(1), receiver.recv())
        .await
        .expect("job must start")
        .expect("start channel must remain open")
}

#[test]
fn raising_concurrency_wakes_jobs_already_waiting_on_the_same_queue() {
    runtime().block_on(async {
        let queue = OcrQueue::new(QueueConfig::new(1, 10).unwrap());
        let (started, mut receiver) = mpsc::unbounded_channel();
        let (first, release_first) = blocked_job(&queue, "first", started.clone());
        assert_eq!(next_started(&mut receiver).await, "first");
        let (second, release_second) = blocked_job(&queue, "second", started);
        assert!(
            tokio::time::timeout(Duration::from_millis(1), receiver.recv())
                .await
                .is_err()
        );

        queue.update_config(QueueConfig::new(2, 10).unwrap());
        assert_eq!(next_started(&mut receiver).await, "second");
        release_first.send(()).unwrap();
        release_second.send(()).unwrap();
        first.await.unwrap();
        second.await.unwrap();
    });
}

#[test]
fn lowering_concurrency_preserves_running_jobs_and_blocks_new_admission() {
    runtime().block_on(async {
        let queue = OcrQueue::new(QueueConfig::new(2, 10).unwrap());
        let (started, mut receiver) = mpsc::unbounded_channel();
        let (first, release_first) = blocked_job(&queue, "first", started.clone());
        let (second, release_second) = blocked_job(&queue, "second", started.clone());
        let mut initial = [
            next_started(&mut receiver).await,
            next_started(&mut receiver).await,
        ];
        initial.sort();
        assert_eq!(initial, ["first", "second"]);
        queue.update_config(QueueConfig::new(1, 10).unwrap());
        let (third, release_third) = blocked_job(&queue, "third", started);

        release_first.send(()).unwrap();
        first.await.unwrap();
        assert!(
            tokio::time::timeout(Duration::from_millis(1), receiver.recv())
                .await
                .is_err(),
            "the remaining active job still occupies the only slot"
        );
        release_second.send(()).unwrap();
        second.await.unwrap();
        assert_eq!(next_started(&mut receiver).await, "third");
        release_third.send(()).unwrap();
        third.await.unwrap();
    });
}

#[test]
fn rate_update_preserves_history_and_releases_waiters_only_after_window_expiry() {
    runtime().block_on(async {
        let queue = OcrQueue::new(QueueConfig::new(2, 2).unwrap());
        let first = queue
            .submit(|_, permit| async move {
                permit
                    .acquire()
                    .await
                    .map_err(|_| DeepInfraError::Cancelled)?;
                Ok(document())
            })
            .unwrap();
        first.await.unwrap();
        queue.update_config(QueueConfig::new(2, 1).unwrap());
        let (sent, mut received) = oneshot::channel();
        let second = queue
            .submit(move |_, permit| async move {
                permit
                    .acquire()
                    .await
                    .map_err(|_| DeepInfraError::Cancelled)?;
                sent.send(()).unwrap();
                Ok(document())
            })
            .unwrap();
        tokio::task::yield_now().await;
        assert!(matches!(
            received.try_recv(),
            Err(oneshot::error::TryRecvError::Empty)
        ));
        tokio::time::advance(Duration::from_secs(59)).await;
        tokio::task::yield_now().await;
        assert!(matches!(
            received.try_recv(),
            Err(oneshot::error::TryRecvError::Empty)
        ));
        tokio::time::advance(Duration::from_secs(1)).await;
        tokio::time::timeout(Duration::from_secs(1), &mut received)
            .await
            .unwrap()
            .unwrap();
        second.await.unwrap();
    });
}

#[test]
fn increasing_rate_wakes_waiters_without_replacing_the_queue() {
    runtime().block_on(async {
        let queue = OcrQueue::new(QueueConfig::new(2, 1).unwrap());
        let first = queue
            .submit(|_, permit| async move {
                permit
                    .acquire()
                    .await
                    .map_err(|_| DeepInfraError::Cancelled)?;
                Ok(document())
            })
            .unwrap();
        first.await.unwrap();
        let (sent, mut received) = oneshot::channel();
        let second = queue
            .submit(move |_, permit| async move {
                permit
                    .acquire()
                    .await
                    .map_err(|_| DeepInfraError::Cancelled)?;
                sent.send(()).unwrap();
                Ok(document())
            })
            .unwrap();
        tokio::task::yield_now().await;
        assert!(matches!(
            received.try_recv(),
            Err(oneshot::error::TryRecvError::Empty)
        ));
        queue.update_config(QueueConfig::new(2, 2).unwrap());
        tokio::time::timeout(Duration::from_secs(1), &mut received)
            .await
            .unwrap()
            .unwrap();
        second.await.unwrap();
    });
}

#[test]
fn dropping_a_running_handle_releases_its_slot_for_another_job() {
    runtime().block_on(async {
        let queue = Arc::new(OcrQueue::new(QueueConfig::new(1, 10).unwrap()));
        let (started, mut receiver) = mpsc::unbounded_channel();
        let (running, _release_running) = blocked_job(&queue, "running", started.clone());
        assert_eq!(next_started(&mut receiver).await, "running");
        let (waiting, release_waiting) = blocked_job(&queue, "waiting", started);
        drop(running);
        assert_eq!(next_started(&mut receiver).await, "waiting");
        release_waiting.send(()).unwrap();
        waiting.await.unwrap();
    });
}

#[test]
fn cancellation_while_waiting_for_rate_permit_stays_responsive_after_update() {
    runtime().block_on(async {
        let queue = OcrQueue::new(QueueConfig::new(2, 1).unwrap());
        queue
            .submit(|_, permit| async move {
                permit
                    .acquire()
                    .await
                    .map_err(|_| DeepInfraError::Cancelled)?;
                Ok(document())
            })
            .unwrap()
            .await
            .unwrap();
        let waiting = queue
            .submit(|_, permit| async move {
                permit
                    .acquire()
                    .await
                    .map_err(|_| DeepInfraError::Cancelled)?;
                Ok(document())
            })
            .unwrap();
        tokio::task::yield_now().await;
        queue.update_config(QueueConfig::new(1, 1).unwrap());
        waiting.cancel();
        let outcome = tokio::time::timeout(Duration::from_secs(1), waiting)
            .await
            .unwrap();
        assert!(matches!(outcome, Err(OcrQueueError::Cancelled)));
    });
}
