//! State machine của OCR job và kết quả/error gắn với job. Crate liên quan: `ocr`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
/// Async OCR job states (CLAUDE.md). Table payload is I4 — not modeled here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OcrJobState {
    Idle,
    Loading,
    Loaded,
    Failed,
}

/// Opaque mock result. Schema of table cells is unspecified (I4).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OcrResult {
    pub text: String,
}

/// Enum `TransitionError` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `TransitionError` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransitionError {
    Illegal {
        from: OcrJobState,
        attempted: &'static str,
    },
}

/// Kiểu `OcrJob` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrJob` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug)]
pub struct OcrJob {
    source_path: String,
    state: OcrJobState,
    result: Option<OcrResult>,
    error: Option<String>,
}

// Khối `impl` liên kết hành vi của `OcrJob` với các trait hoặc method được khai báo bên trong.
impl Default for OcrJob {
    // Hàm `default` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `default` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn default() -> Self {
        Self::new()
    }
}

// Khối `impl` liên kết hành vi của `OcrJob` với các trait hoặc method được khai báo bên trong.
impl OcrJob {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new() -> Self {
        Self {
            source_path: String::new(),
            state: OcrJobState::Idle,
            result: None,
            error: None,
        }
    }

    /// Hàm `state` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `state` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn state(&self) -> OcrJobState {
        self.state
    }

    /// Hàm `source_path` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `source_path` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn source_path(&self) -> &str {
        &self.source_path
    }

    /// Hàm `result` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `result` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn result(&self) -> Option<&OcrResult> {
        self.result.as_ref()
    }

    /// Hàm `error` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `error` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Hàm `is_idle` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `is_idle` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn is_idle(&self) -> bool {
        matches!(self.state, OcrJobState::Idle)
    }

    /// Hàm `is_loading` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `is_loading` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn is_loading(&self) -> bool {
        matches!(self.state, OcrJobState::Loading)
    }

    /// Hàm `is_loaded` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `is_loaded` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn is_loaded(&self) -> bool {
        matches!(self.state, OcrJobState::Loaded)
    }

    /// Hàm `is_failed` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `is_failed` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn is_failed(&self) -> bool {
        matches!(self.state, OcrJobState::Failed)
    }

    /// Hàm `start_loading` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `start_loading` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn start_loading(&mut self, source_path: impl Into<String>) -> Result<(), TransitionError> {
        match self.state {
            from @ (OcrJobState::Idle | OcrJobState::Loaded | OcrJobState::Failed) => {
                tracing::debug!(?from, to = ?OcrJobState::Loading, "OCR job state changed");
                self.source_path = source_path.into();
                self.state = OcrJobState::Loading;
                self.result = None;
                self.error = None;
                Ok(())
            }
            OcrJobState::Loading => Err(TransitionError::Illegal {
                from: OcrJobState::Loading,
                attempted: "start_loading",
            }),
        }
    }

    /// Hàm `complete_loaded` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `complete_loaded` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn complete_loaded(&mut self, result: OcrResult) -> Result<(), TransitionError> {
        match self.state {
            OcrJobState::Loading => {
                self.state = OcrJobState::Loaded;
                self.result = Some(result);
                self.error = None;
                tracing::debug!(from = ?OcrJobState::Loading, to = ?self.state, "OCR job state changed");
                Ok(())
            }
            from => Err(TransitionError::Illegal {
                from,
                attempted: "complete_loaded",
            }),
        }
    }

    /// Hàm `fail` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `fail` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn fail(&mut self, message: impl Into<String>) -> Result<(), TransitionError> {
        match self.state {
            OcrJobState::Loading => {
                self.state = OcrJobState::Failed;
                self.result = None;
                self.error = Some(message.into());
                tracing::debug!(from = ?OcrJobState::Loading, to = ?self.state, "OCR job state changed");
                Ok(())
            }
            from => Err(TransitionError::Illegal {
                from,
                attempted: "fail",
            }),
        }
    }

    /// Hàm `reset_idle` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `reset_idle` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn reset_idle(&mut self) -> Result<(), TransitionError> {
        match self.state {
            from @ (OcrJobState::Loaded | OcrJobState::Failed) => {
                tracing::debug!(?from, to = ?OcrJobState::Idle, "OCR job state changed");
                self.source_path.clear();
                self.state = OcrJobState::Idle;
                self.result = None;
                self.error = None;
                Ok(())
            }
            from => Err(TransitionError::Illegal {
                from,
                attempted: "reset_idle",
            }),
        }
    }
}
