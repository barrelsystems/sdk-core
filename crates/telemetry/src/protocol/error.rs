//! The crate-wide error type and its stable, machine-readable codes.

/// Failures callers can distinguish without parsing diagnostic text.
/// `#[non_exhaustive]`: each domain adds its own variant once it lands,
/// grounded in a real failure its own code needs — never guessed ahead.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum CoreError {
    #[error("{0}")]
    InvalidInput(String),
}

impl CoreError {
    /// Stable machine-readable code; bindings prefix every error message with it.
    pub fn code(&self) -> &'static str {
        match self {
            Self::InvalidInput(_) => "invalid_input",
        }
    }
}
