//! Hợp đồng request OCR, progress, stepper và grammar-check task. Crate liên quan: `ocr`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

// Hằng `NEXT_REQUEST_ID` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
// Usage: đọc `NEXT_REQUEST_ID` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
static NEXT_REQUEST_ID: AtomicU64 = AtomicU64::new(1);

/// Kiểu `RequestId` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `RequestId` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RequestId(u64);

/// Kiểu `OcrRequest` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrRequest` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcrRequest {
    id: RequestId,
    image_path: PathBuf,
}

// Khối `impl` liên kết hành vi của `OcrRequest` với các trait hoặc method được khai báo bên trong.
impl OcrRequest {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new(image_path: impl Into<PathBuf>) -> Self {
        Self {
            id: RequestId(NEXT_REQUEST_ID.fetch_add(1, Ordering::Relaxed)),
            image_path: image_path.into(),
        }
    }

    /// Hàm `id` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `id` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn id(&self) -> RequestId {
        self.id
    }
    /// Hàm `image_path` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `image_path` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn image_path(&self) -> &Path {
        &self.image_path
    }
}

use crate::CancellationToken;

/// Hằng `GRAMMAR_CHECK_MIN_DELAY` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `GRAMMAR_CHECK_MIN_DELAY` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const GRAMMAR_CHECK_MIN_DELAY: Duration = Duration::from_secs(5);
/// Hằng `GRAMMAR_CHECK_MAX_DELAY` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `GRAMMAR_CHECK_MAX_DELAY` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const GRAMMAR_CHECK_MAX_DELAY: Duration = Duration::from_secs(10);

/// Enum `OcrRequestState` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `OcrRequestState` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OcrRequestState {
    Preparing,
    Queued,
    Analyzing,
    Validating,
    GrammarChecking,
    Completed,
    Failed,
    Cancelled,
}

// Khối `impl` liên kết hành vi của `OcrRequestState` với các trait hoặc method được khai báo bên trong.
impl OcrRequestState {
    /// Hàm `stepper_step` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `stepper_step` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn stepper_step(self) -> OcrStepperStep {
        match self {
            Self::Preparing => OcrStepperStep::Preparing,
            Self::Queued => OcrStepperStep::Queued,
            Self::Analyzing => OcrStepperStep::Analyzing,
            Self::Validating => OcrStepperStep::Validating,
            Self::GrammarChecking => OcrStepperStep::GrammarChecking,
            Self::Completed => OcrStepperStep::Completed,
            Self::Failed | Self::Cancelled => OcrStepperStep::from_terminal_state(self),
        }
    }
}

/// Enum `OcrStepperStep` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `OcrStepperStep` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OcrStepperStep {
    Preparing,
    Queued,
    Analyzing,
    Validating,
    GrammarChecking,
    Completed,
}

// Khối `impl` liên kết hành vi của `OcrStepperStep` với các trait hoặc method được khai báo bên trong.
impl OcrStepperStep {
    /// Hằng `fn` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    /// Usage: đọc `fn` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub const fn index(self) -> usize {
        match self {
            Self::Preparing => 0,
            Self::Queued => 1,
            Self::Analyzing => 2,
            Self::Validating => 3,
            Self::GrammarChecking => 4,
            Self::Completed => 5,
        }
    }

    // Hằng `fn` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    // Usage: đọc `fn` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    const fn from_terminal_state(state: OcrRequestState) -> Self {
        match state {
            OcrRequestState::Failed | OcrRequestState::Cancelled => Self::Completed,
            _ => unreachable!(),
        }
    }
}

/// Enum `OcrRequestError` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `OcrRequestError` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OcrRequestError {
    InvalidTransition {
        from: OcrRequestState,
        to: OcrRequestState,
    },
    Cancelled,
}

/// Kiểu `OcrProgress` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrProgress` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcrProgress {
    state: OcrRequestState,
    current_step: OcrStepperStep,
}

// Khối `impl` liên kết hành vi của `OcrProgress` với các trait hoặc method được khai báo bên trong.
impl Default for OcrProgress {
    // Hàm `default` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `default` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn default() -> Self {
        Self::new()
    }
}

// Khối `impl` liên kết hành vi của `OcrProgress` với các trait hoặc method được khai báo bên trong.
impl OcrProgress {
    /// Hằng `fn` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    /// Usage: đọc `fn` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub const fn new() -> Self {
        Self {
            state: OcrRequestState::Preparing,
            current_step: OcrStepperStep::Preparing,
        }
    }

    /// Hằng `fn` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    /// Usage: đọc `fn` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub const fn state(&self) -> OcrRequestState {
        self.state
    }

    /// Hằng `fn` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    /// Usage: đọc `fn` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub const fn current_step(&self) -> OcrStepperStep {
        self.current_step
    }

    /// Hàm `set_state` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_state` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn set_state(&mut self, state: OcrRequestState) -> Result<(), OcrRequestError> {
        if state == OcrRequestState::Cancelled {
            self.state = state;
            return Ok(());
        }
        if self.state == OcrRequestState::Failed || self.state == OcrRequestState::Cancelled {
            return Err(OcrRequestError::InvalidTransition {
                from: self.state,
                to: state,
            });
        }
        if state == OcrRequestState::Failed {
            self.state = state;
            return Ok(());
        }
        if is_valid_transition(self.state, state) {
            self.state = state;
            self.current_step = state.stepper_step();
            Ok(())
        } else {
            Err(OcrRequestError::InvalidTransition {
                from: self.state,
                to: state,
            })
        }
    }
}

// Hàm `is_valid_transition` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `is_valid_transition` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn is_valid_transition(from: OcrRequestState, to: OcrRequestState) -> bool {
    matches!(
        (from, to),
        (OcrRequestState::Preparing, OcrRequestState::Queued)
            | (OcrRequestState::Queued, OcrRequestState::Analyzing)
            | (OcrRequestState::Analyzing, OcrRequestState::Validating)
            | (
                OcrRequestState::Validating,
                OcrRequestState::GrammarChecking
            )
            | (OcrRequestState::GrammarChecking, OcrRequestState::Completed)
    )
}

/// Hàm `random_grammar_check_delay` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `random_grammar_check_delay` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn random_grammar_check_delay() -> Duration {
    Duration::from_secs(fastrand::u64(
        GRAMMAR_CHECK_MIN_DELAY.as_secs()..=GRAMMAR_CHECK_MAX_DELAY.as_secs(),
    ))
}

/// Hàm `run_grammar_check` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `run_grammar_check` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub async fn run_grammar_check(
    request: &mut OcrProgress,
    delay: Duration,
    cancellation: &CancellationToken,
) -> Result<(), OcrRequestError> {
    if request.state() != OcrRequestState::GrammarChecking {
        return Err(OcrRequestError::InvalidTransition {
            from: request.state(),
            to: OcrRequestState::Completed,
        });
    }

    tokio::select! {
        () = tokio::time::sleep(delay) => {
            request.set_state(OcrRequestState::Completed)
        }
        () = cancellation.cancelled() => {
            request.set_state(OcrRequestState::Cancelled)?;
            Err(OcrRequestError::Cancelled)
        }
    }
}

/// Hàm `run_grammar_check_with_random_delay` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `run_grammar_check_with_random_delay` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub async fn run_grammar_check_with_random_delay(
    request: &mut OcrProgress,
    cancellation: &CancellationToken,
) -> Result<(), OcrRequestError> {
    run_grammar_check(request, random_grammar_check_delay(), cancellation).await
}
