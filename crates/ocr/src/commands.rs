//! Các chuyển trạng thái công khai cho OcrJob; mỗi command ủy quyền validation cho model. Crate liên quan: `ocr`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use crate::model::{OcrJob, OcrResult, TransitionError};

// In-memory mock transitions. No network. Cancel is I3 — not here.

pub fn start_loading(
    job: &mut OcrJob,
    source_path: impl Into<String>,
) -> Result<(), TransitionError> {
    job.start_loading(source_path)
}

/// Hàm `complete_loaded` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `complete_loaded` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn complete_loaded(job: &mut OcrJob, result: OcrResult) -> Result<(), TransitionError> {
    job.complete_loaded(result)
}

/// Hàm `fail` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `fail` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn fail(job: &mut OcrJob, message: impl Into<String>) -> Result<(), TransitionError> {
    job.fail(message)
}

/// Hàm `reset_idle` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `reset_idle` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn reset_idle(job: &mut OcrJob) -> Result<(), TransitionError> {
    job.reset_idle()
}
