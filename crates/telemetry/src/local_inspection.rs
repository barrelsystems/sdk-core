//! Loopback-only development inspection. No cloud credentials enter this transport.
mod client;
mod error;

pub use client::{Client, DeliveryResult, FlushResult, Status};
pub use error::Error;

use serde::{Deserialize, Serialize};

pub const DEFAULT_PORT: u16 = 48291;
pub const BATCH_PATH: &str = "/v1/batches";
pub const MAX_BATCH_BYTES: usize = 64 * 1024;

/// Caller-supplied local-inspection configuration; `None` fields fall back to environment or default.
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Options {
    pub enabled: Option<bool>,
    pub port: Option<u16>,
}

/// The fully resolved local-inspection target, after merging [`Options`] with the environment.
#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Destination {
    pub enabled: bool,
    pub port: u16,
    pub cloud_enabled: bool,
}

/// External facts [`Options::resolve`] needs but cannot determine on its own.
pub struct Resolution {
    pub has_cloud_token: bool,
}

impl Options {
    /// Explicit options override environment. A port alone does not enable inspection.
    pub fn resolve(self, Resolution { has_cloud_token }: Resolution) -> Result<Destination, Error> {
        let enabled = match self.enabled {
            Some(value) => value,
            None => match std::env::var("BARREL_LOCAL").as_deref() {
                Ok("1" | "true") => true,
                Ok("0" | "false" | "") | Err(_) => false,
                _ => return Err(Error::InvalidEnableFlag),
            },
        };

        let port = if !enabled {
            DEFAULT_PORT
        } else if let Some(port) = self.port {
            port
        } else {
            std::env::var("BARREL_LOCAL_PORT")
                .ok()
                .map(|value| value.parse::<u16>())
                .transpose()
                .map_err(|_| Error::InvalidPort)?
                .unwrap_or(DEFAULT_PORT)
        };

        if port == 0 || (!enabled && !has_cloud_token) {
            return Err(Error::NoDestination);
        }

        Ok(Destination {
            enabled,
            port,
            cloud_enabled: has_cloud_token,
        })
    }
}
