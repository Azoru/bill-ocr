use crate::model::{OcrJob, OcrResult, TransitionError};

/// In-memory mock transitions. No network. Cancel is I3 — not here.

pub fn start_loading(
    job: &mut OcrJob,
    source_path: impl Into<String>,
) -> Result<(), TransitionError> {
    job.start_loading(source_path)
}

pub fn complete_loaded(job: &mut OcrJob, result: OcrResult) -> Result<(), TransitionError> {
    job.complete_loaded(result)
}

pub fn fail(job: &mut OcrJob, message: impl Into<String>) -> Result<(), TransitionError> {
    job.fail(message)
}

pub fn reset_idle(job: &mut OcrJob) -> Result<(), TransitionError> {
    job.reset_idle()
}
