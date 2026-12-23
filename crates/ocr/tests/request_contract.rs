use std::time::Duration;

use ocr::{CancellationToken, OcrProgress, OcrRequestState, OcrStepperStep, run_grammar_check};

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

fn request_at_validation() -> OcrProgress {
    let mut request = OcrProgress::new();
    request.set_state(OcrRequestState::Queued).unwrap();
    request.set_state(OcrRequestState::Analyzing).unwrap();
    request.set_state(OcrRequestState::Validating).unwrap();
    request
}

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

#[test]
fn terminal_failure_keeps_the_last_active_step_for_stepper_error_display() {
    let mut request = request_at_validation();
    request.set_state(OcrRequestState::GrammarChecking).unwrap();
    request.set_state(OcrRequestState::Failed).unwrap();

    assert_eq!(request.state(), OcrRequestState::Failed);
    assert_eq!(request.current_step(), OcrStepperStep::GrammarChecking);
}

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
