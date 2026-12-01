//! The admission seam for on-demand site processes.
//!
//! Before a routed request is served, the proxy asks
//! [`crate::BackendResolver::admit`] whether the site's processes are ready.
//! The daemon's implementation starts or joins a warm-up and does any waiting
//! itself (including holding a non-navigation request for the configured hold
//! time), so this crate carries no timing policy: it only turns the answer into
//! a response.

use std::any::Any;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use yerd_core::site_process::RequestOrigin;

/// What the proxy knows about a request when it asks for admission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdmitRequest {
    /// Where the request came from.
    pub origin: RequestOrigin,
    /// Whether it is a browser navigation (see
    /// [`crate::pure::warmup::is_navigation`]).
    pub navigation: bool,
}

/// The daemon's answer to [`crate::BackendResolver::admit`].
#[derive(Debug, Clone)]
pub enum Admission {
    /// Serve the request. The lease, when present, travels with the request
    /// (and into an upgraded connection) so the site counts as active until it
    /// is dropped.
    Ready(Option<ActivityLease>),
    /// The site is still warming up: answer `503` with the loading page or a
    /// short text body.
    WarmingUp {
        /// The `Retry-After` to send.
        retry_after: Duration,
    },
    /// The warm-up failed: answer `503` with the failure page. Details are
    /// shown only to local requests.
    Failed {
        /// The process that failed.
        process: String,
        /// Why it failed.
        message: String,
        /// The last lines of its log.
        log_tail: Vec<String>,
        /// The `Retry-After` to send.
        retry_after: Duration,
    },
}

/// A cloneable token that marks a site as active while any clone is alive.
/// The daemon's guard inside releases the lease when the last clone drops.
#[derive(Clone)]
pub struct ActivityLease {
    _guard: Arc<dyn Any + Send + Sync>,
}

impl ActivityLease {
    /// Wraps the daemon's guard.
    pub fn new<G: Any + Send + Sync>(guard: G) -> Self {
        Self {
            _guard: Arc::new(guard),
        }
    }
}

impl fmt::Debug for ActivityLease {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ActivityLease")
    }
}
