//! Wire types for sites opened on the LAN (see [`crate::Request::SetSiteLan`]
//! and [`crate::Request::ListLanSites`]). Field order is the contract.

use serde::{Deserialize, Serialize};

/// One site opened on the LAN.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanSite {
    /// Site name.
    pub site: String,
    /// The site's LAN port, saved in config.
    pub port: u16,
    /// `http://<lan-ip>:<port>`, present only while LAN mode is up and the
    /// LAN IP is known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Whether the daemon is listening on `port` right now. `false` while LAN
    /// mode is off (the port is kept for when it comes back) or when the port
    /// couldn't be bound.
    pub listening: bool,
    /// Why the site may not work as expected from another device.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<LanWarning>,
}

/// A reason a site opened on the LAN may not work from another device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum LanWarning {
    /// An `.env` URL setting (`APP_URL` or `ASSET_URL`) points at a `.test`
    /// host the device can't resolve, so links or assets built from it break.
    LocalEnvUrl {
        /// The `.env` key.
        key: String,
    },
    /// The site uses Vite. Its dev server listens on the host's loopback, so
    /// hot reload won't reach the device; build the assets instead.
    Vite,
}
