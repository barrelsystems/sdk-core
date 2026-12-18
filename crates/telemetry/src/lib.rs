#![forbid(unsafe_code)]
//! Bounded native telemetry collection, recording, persistence and wire encoding.
//!
//! `protocol` holds wire contracts and capability traits; `domain` (one module per
//! telemetry capability) and `service` (recording/persistence/delivery shared by all)
//! arrive separately, once built.
//!
//! `local_inspection` is the opt-in loopback delivery transport.
#[cfg(feature = "local-inspection")]
pub mod local_inspection;
pub mod protocol;

pub use protocol::error::CoreError;
pub use protocol::model::{Arch, Framework, InstallationIdentity, ObservationContext, Platform};

/// The wire protocol's own version, independent of any capability's design.
/// Batch-size and data-point bounds are deliberately not declared here:
/// each is a policy number grounded in real payloads, not guessed ahead.
pub const PROTOCOL_VERSION: u8 = 1;
