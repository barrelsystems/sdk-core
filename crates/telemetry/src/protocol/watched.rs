//! The watched-capability contract: state observed across a begin → observe → end
//! lifecycle, as opposed to a point-in-time sample (see `sampled`).
//!
//! Only the engine-level contract lives here. The host-facing half (options,
//! handles, the resource probe a watch reads through) is Ownership's own
//! vocabulary, defined where Ownership's own types are, not here.
use crate::CoreError;
use std::time::{Duration, Instant};

/// The engine beneath a host-facing watched capability. An anchor is opened, watches
/// attach to it, and it later ends with a bounded grace; verdicts are reported before
/// they are settled, so a caller that fails to durably admit one can observe again
/// instead of losing it.
pub trait WatchRegistry {
    /// What a new anchor is opened as.
    type Anchor;
    /// What a new watch under an anchor describes.
    type Watch;
    /// What the host reports about one watch.
    type Observation;
    /// Evidence produced by an observation; absence means nothing reportable yet.
    type Verdict;

    /// Opens an anchor and returns its opaque identity.
    fn begin(&mut self, anchor: Self::Anchor, now: Instant) -> Result<String, CoreError>;

    /// Attaches a watch to a live anchor and returns the watch's opaque identity.
    fn watch(
        &mut self,
        anchor_id: &str,
        watch: Self::Watch,
        now: Instant,
    ) -> Result<String, CoreError>;

    /// Ends an anchor; its watches become observable once `grace` has elapsed.
    fn end(&mut self, anchor_id: &str, grace: Duration, now: Instant) -> Result<(), CoreError>;

    /// Issues a short-lived token a later observation must echo, or `None` when no
    /// observation is due yet. Capabilities without a challenge never issue one.
    fn arm(&mut self, _watch_id: &str, _now: Instant) -> Result<Option<String>, CoreError> {
        Ok(None)
    }

    /// Evaluates an observation without changing state.
    fn observe(
        &self,
        watch_id: &str,
        observation: &Self::Observation,
        now: Instant,
    ) -> Result<Option<Self::Verdict>, CoreError>;

    /// Records that an observation (and its verdict, if any) was durably admitted.
    fn settle(
        &mut self,
        watch_id: &str,
        observation: &Self::Observation,
        verdict: Option<&Self::Verdict>,
    );
}
