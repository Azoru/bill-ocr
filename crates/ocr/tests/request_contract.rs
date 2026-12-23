//! Các kiểm thử hợp đồng cho module tương ứng; kiểm tra đầu ra quan sát được thay vì triển khai nội bộ. Crate liên quan: `ocr`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::time::Duration;

use ocr::{CancellationToken, OcrProgress, OcrRequestState, OcrStepperStep, run_grammar_check};

// Hàm `grammar_checking_is_a_stepper_state_between_validation_and_completion` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `grammar_checking_is_a_stepper_state_between_validation_and_completion` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn grammar_checking_is_a_stepper_state_between_validation_and_completion() {
    assert_eq!(
        OcrRequestState::Validating.stepper_step(),
        OcrStepperStep::Validating
    );
    assert_eq!(
        OcrRequestState::GrammarChecking.stepper_step(),
        OcrStepperStep::GrammarChecking
    );
    assert_eq!(
        OcrRequestState::Completed.stepper_step(),
        OcrStepperStep::Completed
    );
    assert_eq!(OcrStepperStep::GrammarChecking.index(), 4);
}

// Hàm `request_at_validation` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `request_at_validation` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn request_at_validation() -> OcrProgress {
    let mut request = OcrProgress::new();
    request.set_state(OcrRequestState::Queued).unwrap();
    request.set_state(OcrRequestState::Analyzing).unwrap();
    request.set_state(OcrRequestState::Validating).unwrap();
    request
}

// Hàm `request_transitions_to_grammar_checking_before_completion` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `request_transitions_to_grammar_checking_before_completion` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn request_transitions_to_grammar_checking_before_completion() {
    let mut request = request_at_validation();

    request.set_state(OcrRequestState::GrammarChecking).unwrap();
    assert_eq!(request.state(), OcrRequestState::GrammarChecking);
    assert_eq!(request.current_step(), OcrStepperStep::GrammarChecking);

    request.set_state(OcrRequestState::Completed).unwrap();
    assert_eq!(request.state(), OcrRequestState::Completed);
    assert_eq!(request.current_step(), OcrStepperStep::Completed);
}

// Hàm `terminal_failure_keeps_the_last_active_step_for_stepper_error_display` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `terminal_failure_keeps_the_last_active_step_for_stepper_error_display` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn terminal_failure_keeps_the_last_active_step_for_stepper_error_display() {
    let mut request = request_at_validation();
    request.set_state(OcrRequestState::GrammarChecking).unwrap();
    request.set_state(OcrRequestState::Failed).unwrap();

    assert_eq!(request.state(), OcrRequestState::Failed);
    assert_eq!(request.current_step(), OcrStepperStep::GrammarChecking);
}

// Hàm `grammar_check_waits_for_injected_delay_before_completing` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `grammar_check_waits_for_injected_delay_before_completing` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[tokio::test]
async fn grammar_check_waits_for_injected_delay_before_completing() {
    let mut request = request_at_validation();
    request.set_state(OcrRequestState::GrammarChecking).unwrap();

    let delay = Duration::from_millis(20);
    let started = tokio::time::Instant::now();
    run_grammar_check(&mut request, delay, &CancellationToken::new())
        .await
        .unwrap();

    assert!(started.elapsed() >= delay);
    assert_eq!(request.state(), OcrRequestState::Completed);
}

// Hàm `cancellation_during_grammar_check_does_not_complete_request` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `cancellation_during_grammar_check_does_not_complete_request` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[tokio::test]
async fn cancellation_during_grammar_check_does_not_complete_request() {
    let mut request = request_at_validation();
    request.set_state(OcrRequestState::GrammarChecking).unwrap();
    let token = CancellationToken::new();
    token.cancel();

    let result = run_grammar_check(&mut request, Duration::from_secs(1), &token).await;

    assert!(result.is_err());
    assert_eq!(request.state(), OcrRequestState::Cancelled);
}
