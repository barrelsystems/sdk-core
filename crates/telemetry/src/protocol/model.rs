//! The observation-context wire shape: the identity/environment header every
//! batch is stamped with. Holds nothing about what's measured or how —
//! each capability decides that once it lands, not pre-declared here.
use serde::{Deserialize, Serialize};
use serde_with::{serde_as, DisplayFromStr};

/// The host-supplied identity and environment every batch is stamped with.
#[serde_as]
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ObservationContext {
    #[serde_as(as = "DisplayFromStr")]
    pub installation_id: InstallationIdentity,
    pub session_id: String,
    pub channel: String,
    pub observed_version: String,
    pub framework: Framework,
    pub sdk_version: String,
    pub platform: Platform,
    pub arch: Arch,
}

/// A session with no cloud destination at all (`"local"` on the wire), or a
/// concrete installation identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallationIdentity {
    Local,
    Cloud(uuid::Uuid),
}

impl std::fmt::Display for InstallationIdentity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Local => f.write_str("local"),
            Self::Cloud(id) => write!(f, "{id}"),
        }
    }
}

impl std::str::FromStr for InstallationIdentity {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        if value == "local" {
            return Ok(Self::Local);
        }
        uuid::Uuid::parse_str(value)
            .map(Self::Cloud)
            .map_err(|_| "expected \"local\" or a UUID")
    }
}

/// Normalized wire spellings every binding already converges on (Electron's
/// own `process.platform`/`process.arch`, and what Tauri/Swift map their
/// native values to) — not every OS-native spelling a binding could send.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Framework {
    Electron,
    Tauri,
    Swift,
}

impl Framework {
    /// The wire spelling for this framework.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Electron => "electron",
            Self::Tauri => "tauri",
            Self::Swift => "swift",
        }
    }
}

/// Normalized wire spelling of the host operating system.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Darwin,
    Win32,
    Linux,
}

impl Platform {
    /// The wire spelling for this platform.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Darwin => "darwin",
            Self::Win32 => "win32",
            Self::Linux => "linux",
        }
    }
}

/// Normalized wire spelling of the host CPU architecture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Arch {
    X64,
    Arm64,
    Ia32,
    Arm,
}

impl Arch {
    /// The wire spelling for this architecture.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::X64 => "x64",
            Self::Arm64 => "arm64",
            Self::Ia32 => "ia32",
            Self::Arm => "arm",
        }
    }
}
