pub mod commands;
mod config;
pub mod deepinfra;
pub mod document;
pub mod model;
pub mod queue;
pub mod request;

pub use commands::{complete_loaded, fail, reset_idle, start_loading};
pub use config::{OcrProvider, OcrSettings};
pub use deepinfra::{
    DEFAULT_DEEPINFRA_MODEL, DEFAULT_DEEPINFRA_SYSTEM_PROMPT, SUPPORTED_OCR_MODELS, DeepInfraConfig, DeepInfraError,
    DeepInfraReport, parse_document, run_deepinfra, run_deepinfra_document,
    run_deepinfra_document_with_permit,
};
pub use document::{
    DocumentMetadata, OcrCell, OcrColumn, OcrDocument, OcrFooter, OcrKeyValuePair, OcrPage, OcrRow,
    OcrSignatureRegion, OcrTable, OcrTextRegion, OcrValue,
};
pub use model::{OcrJob, OcrJobState, OcrResult, TransitionError};
pub use queue::{
    CancellationToken, OcrQueue, OcrQueueError, OcrTaskHandle, QueueConfig, RequestPermit,
};
pub use request::{
    GRAMMAR_CHECK_MAX_DELAY, GRAMMAR_CHECK_MIN_DELAY, OcrProgress, OcrRequest, OcrRequestError,
    OcrRequestState, OcrStepperStep, RequestId, random_grammar_check_delay, run_grammar_check,
    run_grammar_check_with_random_delay,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transitions_emit_state_without_sensitive_payloads() {
        use std::io::{self, Write};
        use std::sync::{Arc, Mutex};

        #[derive(Clone)]
        struct Buffer(Arc<Mutex<Vec<u8>>>);
        impl Write for Buffer {
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let buffer = Buffer(Arc::new(Mutex::new(Vec::new())));
        let writer = buffer.clone();
        let subscriber = tracing_subscriber::fmt()
            .without_time()
            .with_ansi(false)
            .with_max_level(tracing::Level::DEBUG)
            .with_writer(move || writer.clone())
            .finish();
        tracing::subscriber::with_default(subscriber, || {
            let mut job = OcrJob::new();
            start_loading(&mut job, "private-image.png").unwrap();
            complete_loaded(
                &mut job,
                OcrResult {
                    text: "private-result".into(),
                },
            )
            .unwrap();
            start_loading(&mut job, "private-image.png").unwrap();
            fail(&mut job, "private-error").unwrap();
            reset_idle(&mut job).unwrap();
        });
        let output = String::from_utf8(buffer.0.lock().unwrap().clone()).unwrap();
        assert_eq!(output.matches("OCR job state changed").count(), 5);
        for state in ["Idle", "Loading", "Loaded", "Failed"] {
            assert!(output.contains(state), "missing {state}: {output}");
        }
        assert!(!output.contains("private-"));
    }

    fn assert_idle(job: &OcrJob) {
        assert_eq!(job.state(), OcrJobState::Idle);
        assert!(job.is_idle());
        assert!(job.result().is_none());
        assert!(job.error().is_none());
        assert!(job.source_path().is_empty());
    }

    #[test]
    fn new_job_is_idle() {
        assert_idle(&OcrJob::new());
        assert_idle(&OcrJob::default());
    }

    #[test]
    fn idle_to_loading() {
        let mut job = OcrJob::new();
        start_loading(&mut job, "a.png").unwrap();
        assert_eq!(job.state(), OcrJobState::Loading);
        assert!(job.is_loading());
        assert_eq!(job.source_path(), "a.png");
        assert!(job.result().is_none());
        assert!(job.error().is_none());
    }

    #[test]
    fn loading_to_loaded() {
        let mut job = OcrJob::new();
        start_loading(&mut job, "a.png").unwrap();
        complete_loaded(
            &mut job,
            OcrResult {
                text: "mock".into(),
            },
        )
        .unwrap();
        assert_eq!(job.state(), OcrJobState::Loaded);
        assert!(job.is_loaded());
        assert_eq!(job.result().map(|r| r.text.as_str()), Some("mock"));
        assert!(job.error().is_none());
        assert_eq!(job.source_path(), "a.png");
    }

    #[test]
    fn loading_to_failed() {
        let mut job = OcrJob::new();
        start_loading(&mut job, "a.png").unwrap();
        fail(&mut job, "timeout").unwrap();
        assert_eq!(job.state(), OcrJobState::Failed);
        assert!(job.is_failed());
        assert!(job.result().is_none());
        assert_eq!(job.error(), Some("timeout"));
    }

    #[test]
    fn loaded_reset_to_idle() {
        let mut job = OcrJob::new();
        start_loading(&mut job, "a.png").unwrap();
        complete_loaded(&mut job, OcrResult::default()).unwrap();
        reset_idle(&mut job).unwrap();
        assert_idle(&job);
    }

    #[test]
    fn failed_reset_to_idle() {
        let mut job = OcrJob::new();
        start_loading(&mut job, "a.png").unwrap();
        fail(&mut job, "err").unwrap();
        reset_idle(&mut job).unwrap();
        assert_idle(&job);
    }

    #[test]
    fn loaded_can_start_new_loading() {
        let mut job = OcrJob::new();
        start_loading(&mut job, "a.png").unwrap();
        complete_loaded(&mut job, OcrResult { text: "old".into() }).unwrap();
        start_loading(&mut job, "b.jpg").unwrap();
        assert!(job.is_loading());
        assert_eq!(job.source_path(), "b.jpg");
        assert!(job.result().is_none());
    }

    #[test]
    fn failed_can_start_new_loading() {
        let mut job = OcrJob::new();
        start_loading(&mut job, "a.png").unwrap();
        fail(&mut job, "err").unwrap();
        start_loading(&mut job, "b.jpg").unwrap();
        assert!(job.is_loading());
        assert!(job.error().is_none());
        assert_eq!(job.source_path(), "b.jpg");
    }

    #[test]
    fn cannot_start_while_loading() {
        let mut job = OcrJob::new();
        start_loading(&mut job, "a.png").unwrap();
        let err = start_loading(&mut job, "b.png").unwrap_err();
        assert_eq!(
            err,
            TransitionError::Illegal {
                from: OcrJobState::Loading,
                attempted: "start_loading",
            }
        );
        assert_eq!(job.source_path(), "a.png");
    }

    #[test]
    fn cannot_complete_from_idle() {
        let mut job = OcrJob::new();
        assert!(complete_loaded(&mut job, OcrResult::default()).is_err());
        assert_idle(&job);
    }

    #[test]
    fn cannot_fail_from_idle() {
        let mut job = OcrJob::new();
        assert!(fail(&mut job, "x").is_err());
        assert_idle(&job);
    }

    #[test]
    fn cannot_reset_from_idle_or_loading() {
        let mut job = OcrJob::new();
        assert!(reset_idle(&mut job).is_err());
        start_loading(&mut job, "a.png").unwrap();
        assert!(reset_idle(&mut job).is_err());
        assert!(job.is_loading());
    }

    #[test]
    fn cannot_complete_from_loaded_or_failed() {
        let mut job = OcrJob::new();
        start_loading(&mut job, "a.png").unwrap();
        complete_loaded(&mut job, OcrResult::default()).unwrap();
        assert!(complete_loaded(&mut job, OcrResult::default()).is_err());

        let mut job = OcrJob::new();
        start_loading(&mut job, "a.png").unwrap();
        fail(&mut job, "x").unwrap();
        assert!(complete_loaded(&mut job, OcrResult::default()).is_err());
    }

    #[test]
    fn cannot_fail_from_loaded() {
        let mut job = OcrJob::new();
        start_loading(&mut job, "a.png").unwrap();
        complete_loaded(&mut job, OcrResult::default()).unwrap();
        assert!(fail(&mut job, "x").is_err());
        assert!(job.is_loaded());
    }
}
