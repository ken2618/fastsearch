use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    InvalidConfig { reason: String },
    InvalidDocument { reason: String },
    NotAvailable { feature: String },
}

impl Error {
    pub fn code(&self) -> &'static str {
        match self {
            Error::InvalidConfig { .. } => "invalid_config",
            Error::InvalidDocument { .. } => "invalid_document",
            Error::NotAvailable { .. } => "not_available",
        }
    }

    pub fn detail(&self) -> &str {
        match self {
            Error::InvalidConfig { reason } | Error::InvalidDocument { reason } => reason,
            Error::NotAvailable { feature } => feature,
        }
    }

    pub(crate) fn invalid_config(reason: impl Into<String>) -> Self {
        Error::InvalidConfig {
            reason: reason.into(),
        }
    }

    pub(crate) fn invalid_document(reason: impl Into<String>) -> Self {
        Error::InvalidDocument {
            reason: reason.into(),
        }
    }

    pub(crate) fn not_available(feature: &str) -> Self {
        Error::NotAvailable {
            feature: feature.to_owned(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InvalidConfig { reason } => write!(f, "invalid config: {reason}"),
            Error::InvalidDocument { reason } => write!(f, "invalid document: {reason}"),
            Error::NotAvailable { feature } => write!(f, "{feature} is not available yet"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T, E = Error> = std::result::Result<T, E>;
