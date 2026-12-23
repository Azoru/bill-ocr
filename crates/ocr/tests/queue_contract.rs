//! Các kiểm thử hợp đồng cho module tương ứng; kiểm tra đầu ra quan sát được thay vì triển khai nội bộ. Crate liên quan: `ocr`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::{sync::Arc, time::Duration};

use ocr::{DeepInfraError, OcrDocument, OcrQueue, OcrQueueError, OcrTaskHandle, QueueConfig};

// Hàm `test_document` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `test_document` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn test_document() -> OcrDocument {
    serde_json::from_value(serde_json::json!({
        "document_metadata": {
            "title": null,
            "issued_date": null,
            "issuer_name": null,
            "has_national_header": false,
            "national_header": null,
            "has_national_motto": false,
            "national_motto": null
        },
        "pages": [{"page_index": 0, "width": 1, "height": 1}],
        "tables": [],
        "footer": {"key_value_pairs": [], "signature_regions": [], "text_regions": []}
    }))
    .expect("valid test document")
}

// Hàm `runtime` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `runtime` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("Tokio runtime")
}

// Hàm `queue_config_requires_positive_slots_and_rate_limit` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `queue_config_requires_positive_slots_and_rate_limit` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn queue_config_requires_positive_slots_and_rate_limit() {
    assert!(QueueConfig::new(0, 10).is_err());
    assert!(QueueConfig::new(2, 0).is_err());
    assert_eq!(
        QueueConfig::new(2, 10).unwrap().max_concurrent_requests(),
        2
    );
    assert_eq!(QueueConfig::new(2, 10).unwrap().requests_per_minute(), 10);
}

// Hàm `submit_returns_handle_without_waiting_for_previous_tasks` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `submit_returns_handle_without_waiting_for_previous_tasks` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn submit_returns_handle_without_waiting_for_previous_tasks() {
    runtime().block_on(async {
        let queue = OcrQueue::new(QueueConfig::new(2, 10).unwrap());
        let first: OcrTaskHandle = queue
            .submit(|_token, _permit| async {
                tokio::time::sleep(Duration::from_millis(50)).await;
                Ok::<_, DeepInfraError>(test_document())
            })
            .expect("submit first task");
        let second = queue
            .submit(|_token, _permit| async { Ok::<_, DeepInfraError>(test_document()) })
            .expect("submit second task");

        let result = second.await.expect("second task result");
        assert!(!result.tables().is_empty() || result.pages.len() == 1);
        assert!(first.await.is_ok());
    });
}

// Hàm `queue_never_exceeds_configured_worker_slots` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `queue_never_exceeds_configured_worker_slots` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn queue_never_exceeds_configured_worker_slots() {
    runtime().block_on(async {
        let queue = OcrQueue::new(QueueConfig::new(2, 10).unwrap());
        let running = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let peak = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let mut handles = Vec::new();

        for _ in 0..4 {
            let running = Arc::clone(&running);
            let peak = Arc::clone(&peak);
            handles.push(
                queue
                    .submit(move |_token, _permit| async move {
                        let current = running.fetch_add(1, std::sync::atomic::Ordering::SeqCst) + 1;
                        peak.fetch_max(current, std::sync::atomic::Ordering::SeqCst);
                        tokio::time::sleep(Duration::from_millis(10)).await;
                        running.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
                        Ok::<_, DeepInfraError>(test_document())
                    })
                    .expect("submit task"),
            );
        }

        for handle in handles {
            handle.await.expect("task result");
        }
        assert!(peak.load(std::sync::atomic::Ordering::SeqCst) <= 2);
    });
}

// Hàm `each_attempt_must_acquire_its_own_rate_limit_permit` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `each_attempt_must_acquire_its_own_rate_limit_permit` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn each_attempt_must_acquire_its_own_rate_limit_permit() {
    runtime().block_on(async {
        let queue = OcrQueue::new(QueueConfig::new(2, 1).unwrap());
        let (started_sender, started_receiver) = tokio::sync::oneshot::channel();
        let first = queue
            .submit(move |token, permit| async move {
                permit
                    .acquire()
                    .await
                    .map_err(|_| DeepInfraError::Cancelled)?;
                started_sender.send(()).expect("first attempt started");
                while !token.is_cancelled() {
                    tokio::task::yield_now().await;
                }
                Err(DeepInfraError::Cancelled)
            })
            .expect("submit first attempt");
        started_receiver.await.expect("first attempt signal");

        let mut second = queue
            .submit(|_token, permit| async move {
                permit
                    .acquire()
                    .await
                    .map_err(|_| DeepInfraError::Cancelled)?;
                Ok::<_, DeepInfraError>(test_document())
            })
            .expect("submit second attempt");

        assert!(
            tokio::time::timeout(Duration::from_millis(20), &mut second)
                .await
                .is_err()
        );
        first.cancel();
        second.cancel();
        assert!(matches!(first.await, Err(OcrQueueError::Cancelled)));
        assert!(matches!(second.await, Err(OcrQueueError::Cancelled)));
    });
}

// Hàm `cancellation_aborts_waiting_and_running_tasks` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `cancellation_aborts_waiting_and_running_tasks` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn cancellation_aborts_waiting_and_running_tasks() {
    runtime().block_on(async {
        let queue = OcrQueue::new(QueueConfig::new(1, 10).unwrap());
        let running = queue
            .submit(|token, _permit| async move {
                while !token.is_cancelled() {
                    tokio::task::yield_now().await;
                }
                Err(DeepInfraError::Cancelled)
            })
            .expect("submit running task");
        let waiting = queue
            .submit(|_token, _permit| async { Ok::<_, DeepInfraError>(test_document()) })
            .expect("submit waiting task");

        running.cancel();
        waiting.cancel();

        assert!(matches!(running.await, Err(OcrQueueError::Cancelled)));
        assert!(matches!(waiting.await, Err(OcrQueueError::Cancelled)));
    });
}
