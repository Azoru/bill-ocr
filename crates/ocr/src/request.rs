use std::{
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

static NEXT_REQUEST_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RequestId(u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcrRequest {
    id: RequestId,
    image_path: PathBuf,
}

impl OcrRequest {
    pub fn new(image_path: impl Into<PathBuf>) -> Self {
        Self {
            id: RequestId(NEXT_REQUEST_ID.fetch_add(1, Ordering::Relaxed)),
            image_path: image_path.into(),
        }
    }

    pub fn id(&self) -> RequestId {
        self.id
    }
    pub fn image_path(&self) -> &Path {
        &self.image_path
    }
}

use crate::CancellationToken;

pub const GRAMMAR_CHECK_MIN_DELAY: Duration = Duration::from_secs(5);
pub const GRAMMAR_CHECK_MAX_DELAY: Duration = Duration::from_secs(10);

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

impl OcrRequestState {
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OcrStepperStep {
    Preparing,
    Queued,
    Analyzing,
    Validating,
    GrammarChecking,
    Completed,
}

impl OcrStepperStep {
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

    const fn from_terminal_state(state: OcrRequestState) -> Self {
        match state {
            OcrRequestState::Failed | OcrRequestState::Cancelled => Self::Completed,
            _ => unreachable!(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OcrRequestError {
    InvalidTransition {
        from: OcrRequestState,
        to: OcrRequestState,
    },
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OcrProgress {
    state: OcrRequestState,
    current_step: OcrStepperStep,
}

impl Default for OcrProgress {
    fn default() -> Self {
        Self::new()
    }
}

impl OcrProgress {
    pub const fn new() -> Self {
        Self {
            state: OcrRequestState::Preparing,
            current_step: OcrStepperStep::Preparing,
        }
    }

    pub const fn state(&self) -> OcrRequestState {
        self.state
    }

    pub const fn current_step(&self) -> OcrStepperStep {
        self.current_step
    }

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

pub fn random_grammar_check_delay() -> Duration {
    Duration::from_secs(fastrand::u64(
        GRAMMAR_CHECK_MIN_DELAY.as_secs()..=GRAMMAR_CHECK_MAX_DELAY.as_secs(),
    ))
}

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

pub async fn run_grammar_check_with_random_delay(
    request: &mut OcrProgress,
    cancellation: &CancellationToken,
) -> Result<(), OcrRequestError> {
    run_grammar_check(request, random_grammar_check_delay(), cancellation).await
}
