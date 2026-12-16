//! Authoritative *.test DNS responder for Yerd.

#![forbid(unsafe_code)]

mod answer;
mod error;
mod responder;
mod server;

pub use answer::Answer;
pub use error::{BindProto, DnsError};
pub use responder::{PendingTld, Responder};
pub use server::{AnswerAddrs, Bound};

/// TTL on every A/AAAA record we hand out.
pub const ANSWER_TTL_SECS: u32 = 60;

/// Number of UDP/TCP port-pair attempts on the ephemeral path.
pub(crate) const RETRY_BUDGET: usize = 5;
