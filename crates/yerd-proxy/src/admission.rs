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
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};
use std::time::Duration;

use bytes::Bytes;
use http_body::{Body, Frame, SizeHint};
use hyper::Response;
use yerd_core::site_process::RequestOrigin;

use crate::forward::BoxBody;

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

/// A response body that keeps an [`ActivityLease`] alive until it ends or is
/// dropped.
struct LeasedBody {
    inner: BoxBody,
    _lease: ActivityLease,
}

impl Body for LeasedBody {
    type Data = Bytes;
    type Error = std::io::Error;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, std::io::Error>>> {
        Pin::new(&mut self.inner).poll_frame(cx)
    }

    fn is_end_stream(&self) -> bool {
        self.inner.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.inner.size_hint()
    }
}

/// Ties `lease` to `resp`'s body, so a streamed response (server-sent events,
/// a slow download) keeps the site active until the client has it all or goes
/// away, not just until the headers are sent.
pub(crate) fn hold_lease(
    resp: Response<BoxBody>,
    lease: Option<ActivityLease>,
) -> Response<BoxBody> {
    match lease {
        Some(lease) => resp.map(|inner| {
            BoxBody::new(LeasedBody {
                inner,
                _lease: lease,
            })
        }),
        None => resp,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use http_body_util::BodyExt;
    use tokio::sync::mpsc;

    use super::*;

    struct DropCounter(Arc<AtomicUsize>);

    impl Drop for DropCounter {
        fn drop(&mut self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    struct ChannelBody(mpsc::Receiver<Bytes>);

    impl Body for ChannelBody {
        type Data = Bytes;
        type Error = std::io::Error;

        fn poll_frame(
            mut self: Pin<&mut Self>,
            cx: &mut Context<'_>,
        ) -> Poll<Option<Result<Frame<Bytes>, std::io::Error>>> {
            self.0
                .poll_recv(cx)
                .map(|item| item.map(|b| Ok(Frame::data(b))))
        }
    }

    fn streamed() -> (Response<BoxBody>, mpsc::Sender<Bytes>) {
        let (tx, rx) = mpsc::channel(4);
        (Response::new(BoxBody::new(ChannelBody(rx))), tx)
    }

    #[tokio::test]
    async fn the_lease_lives_until_a_streamed_body_ends() {
        let drops = Arc::new(AtomicUsize::new(0));
        let (resp, tx) = streamed();
        let mut body =
            hold_lease(resp, Some(ActivityLease::new(DropCounter(drops.clone())))).into_body();
        tx.send(Bytes::from_static(b"event: tick\n\n"))
            .await
            .unwrap();
        assert!(body.frame().await.is_some());
        assert_eq!(drops.load(Ordering::SeqCst), 0);
        drop(tx);
        assert!(body.frame().await.is_none());
        assert_eq!(drops.load(Ordering::SeqCst), 0);
        drop(body);
        assert_eq!(drops.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn a_dropped_body_releases_the_lease() {
        let drops = Arc::new(AtomicUsize::new(0));
        let (resp, _tx) = streamed();
        let resp = hold_lease(resp, Some(ActivityLease::new(DropCounter(drops.clone()))));
        assert_eq!(drops.load(Ordering::SeqCst), 0);
        drop(resp);
        assert_eq!(drops.load(Ordering::SeqCst), 1);
    }
}
