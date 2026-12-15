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
}

pub type Result<T> = std::result::Result<T, PlsError>;
