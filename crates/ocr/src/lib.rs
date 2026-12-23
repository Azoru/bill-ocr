//! Public boundary của crate và nơi re-export các API mà crate khác được phép dùng. Crate liên quan: `ocr`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
pub mod commands;
// Module `config` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
mod config;
/// Module `deepinfra` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
pub mod deepinfra;
/// Module `document` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
pub mod document;
/// Module `model` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
pub mod model;
/// Module `queue` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
pub mod queue;
/// Module `request` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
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

// Module `tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod tests {
    use super::*;

    // Hàm `transitions_emit_state_without_sensitive_payloads` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `transitions_emit_state_without_sensitive_payloads` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn transitions_emit_state_without_sensitive_payloads() {
        use std::io::{self, Write};
        use std::sync::{Arc, Mutex};

        // Kiểu `Buffer` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
        // Usage: khởi tạo `Buffer` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
        // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
        #[derive(Clone)]
        struct Buffer(Arc<Mutex<Vec<u8>>>);
        // Khối `impl` liên kết hành vi của `Buffer` với các trait hoặc method được khai báo bên trong.
        impl Write for Buffer {
            // Hàm `write` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
            // Usage: gọi `write` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
            // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(bytes);
                Ok(bytes.len())
            }
            // Hàm `flush` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
            // Usage: gọi `flush` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
            // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    // Hàm `assert_idle` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `assert_idle` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn assert_idle(job: &OcrJob) {
        assert_eq!(job.state(), OcrJobState::Idle);
        assert!(job.is_idle());
        assert!(job.result().is_none());
        assert!(job.error().is_none());
        assert!(job.source_path().is_empty());
    }

    // Hàm `new_job_is_idle` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `new_job_is_idle` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn new_job_is_idle() {
        assert_idle(&OcrJob::new());
        assert_idle(&OcrJob::default());
    }

    // Hàm `idle_to_loading` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `idle_to_loading` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    // Hàm `loading_to_loaded` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `loading_to_loaded` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    // Hàm `loading_to_failed` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `loading_to_failed` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    // Hàm `loaded_reset_to_idle` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `loaded_reset_to_idle` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn loaded_reset_to_idle() {
        let mut job = OcrJob::new();
        start_loading(&mut job, "a.png").unwrap();
        complete_loaded(&mut job, OcrResult::default()).unwrap();
        reset_idle(&mut job).unwrap();
        assert_idle(&job);
    }

    // Hàm `failed_reset_to_idle` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `failed_reset_to_idle` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn failed_reset_to_idle() {
        let mut job = OcrJob::new();
        start_loading(&mut job, "a.png").unwrap();
        fail(&mut job, "err").unwrap();
        reset_idle(&mut job).unwrap();
        assert_idle(&job);
    }

    // Hàm `loaded_can_start_new_loading` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `loaded_can_start_new_loading` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    // Hàm `failed_can_start_new_loading` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `failed_can_start_new_loading` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    // Hàm `cannot_start_while_loading` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `cannot_start_while_loading` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    // Hàm `cannot_complete_from_idle` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `cannot_complete_from_idle` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn cannot_complete_from_idle() {
        let mut job = OcrJob::new();
        assert!(complete_loaded(&mut job, OcrResult::default()).is_err());
        assert_idle(&job);
    }

    // Hàm `cannot_fail_from_idle` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `cannot_fail_from_idle` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn cannot_fail_from_idle() {
        let mut job = OcrJob::new();
        assert!(fail(&mut job, "x").is_err());
        assert_idle(&job);
    }

    // Hàm `cannot_reset_from_idle_or_loading` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `cannot_reset_from_idle_or_loading` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn cannot_reset_from_idle_or_loading() {
        let mut job = OcrJob::new();
        assert!(reset_idle(&mut job).is_err());
        start_loading(&mut job, "a.png").unwrap();
        assert!(reset_idle(&mut job).is_err());
        assert!(job.is_loading());
    }

    // Hàm `cannot_complete_from_loaded_or_failed` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `cannot_complete_from_loaded_or_failed` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    // Hàm `cannot_fail_from_loaded` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `cannot_fail_from_loaded` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn cannot_fail_from_loaded() {
        let mut job = OcrJob::new();
        start_loading(&mut job, "a.png").unwrap();
        complete_loaded(&mut job, OcrResult::default()).unwrap();
        assert!(fail(&mut job, "x").is_err());
        assert!(job.is_loaded());
    }
}
