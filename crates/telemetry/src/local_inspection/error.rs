use std::io;

/// Local-inspection failures, distinguishable without parsing message text.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    #[error("BARREL_LOCAL must be 1, true, 0 or false")]
    InvalidEnableFlag,
    #[error("invalid BARREL_LOCAL_PORT")]
    InvalidPort,
    #[error("configure a cloud token or enable local inspection")]
    NoDestination,
    #[error("inspection paused")]
    Paused,
    #[error("invalid local response")]
    InvalidResponse,
    #[error("local batch rejected")]
    Rejected,
    #[error("local acknowledgement mismatch")]
    AcknowledgementMismatch,
    #[error("local HTTP exchange: {0}")]
    Http(#[from] ureq::Error),
    #[error("local transport: {0}")]
    Io(#[from] io::Error),
}
