use std::{sync::Arc, time::Duration};

use ocr::{DeepInfraError, OcrDocument, OcrQueue, OcrQueueError, OcrTaskHandle, QueueConfig};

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

fn runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("Tokio runtime")
}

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
