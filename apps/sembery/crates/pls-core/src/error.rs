use thiserror::Error;

/// Errors raised while resolving data, models or numerical work.
#[derive(Debug, Error)]
pub enum PlsError {
    #[error("dataset is empty")]
    EmptyDataset,
    #[error("row {0} has {1} values, expected {2}")]
    RaggedRow(usize, usize, usize),
    #[error("unknown column: {0}")]
    UnknownColumn(String),
    #[error("unknown construct: {0}")]
    UnknownConstruct(String),
    #[error("construct {0} has no indicators")]
    EmptyConstruct(String),
    #[error("indicator {0} is used by more than one construct")]
    DuplicateIndicator(String),
    #[error("path refers to unknown construct: {0}")]
    UnknownPathConstruct(String),
    #[error("self path on {0}")]
    SelfPath(String),
    #[error("model has no constructs")]
    EmptyModel,
    #[error("numerical failure: {0}")]
    Numerical(String),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("data error: {0}")]
    Data(String),
    #[error("calculation cancelled")]
    Cancelled,
}

pub type Result<T> = std::result::Result<T, PlsError>;

/// Cooperative cancellation check shared by long-running analyses.
pub(crate) fn cancelled(cancel: Option<&std::sync::atomic::AtomicBool>) -> bool {
    cancel.is_some_and(|flag| flag.load(std::sync::atomic::Ordering::Relaxed))
}

pub(crate) fn check_cancel(cancel: Option<&std::sync::atomic::AtomicBool>) -> Result<()> {
    if cancelled(cancel) {
        Err(PlsError::Cancelled)
    } else {
        Ok(())
    }
}
