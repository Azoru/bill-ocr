//! Các kiểm thử hợp đồng cho module tương ứng; kiểm tra đầu ra quan sát được thay vì triển khai nội bộ. Crate liên quan: `ocr`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::{sync::Arc, time::Duration};

use ocr::{DeepInfraError, OcrDocument, OcrQueue, OcrQueueError, OcrTaskHandle, QueueConfig};
use tokio::sync::{mpsc, oneshot};

// Hàm `runtime` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `runtime` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
        .unwrap()
}

// Hàm `document` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `document` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Hàm `blocked_job` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `blocked_job` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Hàm `next_started` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `next_started` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
async fn next_started(receiver: &mut mpsc::UnboundedReceiver<&'static str>) -> &'static str {
    tokio::time::timeout(Duration::from_secs(1), receiver.recv())
        .await
        .expect("job must start")
        .expect("start channel must remain open")
}

// Hàm `raising_concurrency_wakes_jobs_already_waiting_on_the_same_queue` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `raising_concurrency_wakes_jobs_already_waiting_on_the_same_queue` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Hàm `lowering_concurrency_preserves_running_jobs_and_blocks_new_admission` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `lowering_concurrency_preserves_running_jobs_and_blocks_new_admission` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Hàm `rate_update_preserves_history_and_releases_waiters_only_after_window_expiry` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `rate_update_preserves_history_and_releases_waiters_only_after_window_expiry` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Hàm `increasing_rate_wakes_waiters_without_replacing_the_queue` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `increasing_rate_wakes_waiters_without_replacing_the_queue` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Hàm `dropping_a_running_handle_releases_its_slot_for_another_job` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `dropping_a_running_handle_releases_its_slot_for_another_job` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Hàm `cancellation_while_waiting_for_rate_permit_stays_responsive_after_update` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `cancellation_while_waiting_for_rate_permit_stays_responsive_after_update` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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
