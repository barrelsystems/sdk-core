//! The sampled-capability contract: a point-in-time reading of a subject,
//! as opposed to a begin -> observe -> end lifecycle (see `watched`).
//! How discovery status is reported on the wire is resource_sampling's call.
use serde::{Deserialize, Serialize};
use std::time::Instant;

/// A discoverable, platform-dependent capability's own chosen identity —
/// an open string, not a closed enum, so a new capability earns its id
/// when it lands without this contract ever needing to be edited.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(transparent)]
pub struct CapabilityId(pub String);

/// One collector of one kind of point-in-time value about a `Subject` (`()` when it reads
/// only the host process itself).
///
/// `sample` takes `&mut self` and the monotonic `now` because rate counters (CPU, GPU,
/// main-thread delay) measure against their own prior reading.
///
/// There is no error channel: `None` means nothing to report for this subject now, never a
/// zero reading, and a failed native read is one of the reasons for `None`.
pub trait SampledCapability<Subject: ?Sized> {
    type Snapshot;

    /// Discovery identity, or `None` for a baseline counter with no discovery entry.
    fn id(&self) -> Option<CapabilityId>;

    fn sample(&mut self, subject: &Subject, now: Instant) -> Option<Self::Snapshot>;
}
