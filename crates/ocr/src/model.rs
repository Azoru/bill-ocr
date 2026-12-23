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

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransitionError {
    Illegal {
        from: OcrJobState,
        attempted: &'static str,
    },
}

#[derive(Clone, Debug)]
pub struct OcrJob {
    source_path: String,
    state: OcrJobState,
    result: Option<OcrResult>,
    error: Option<String>,
}

impl Default for OcrJob {
    fn default() -> Self {
        Self::new()
    }
}

impl OcrJob {
    pub fn new() -> Self {
        Self {
            source_path: String::new(),
            state: OcrJobState::Idle,
            result: None,
            error: None,
        }
    }

    pub fn state(&self) -> OcrJobState {
        self.state
    }

    pub fn source_path(&self) -> &str {
        &self.source_path
    }

    pub fn result(&self) -> Option<&OcrResult> {
        self.result.as_ref()
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn is_idle(&self) -> bool {
        matches!(self.state, OcrJobState::Idle)
    }

    pub fn is_loading(&self) -> bool {
        matches!(self.state, OcrJobState::Loading)
    }

    pub fn is_loaded(&self) -> bool {
        matches!(self.state, OcrJobState::Loaded)
    }

    pub fn is_failed(&self) -> bool {
        matches!(self.state, OcrJobState::Failed)
    }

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
