//! Pure-Rust responder: maps `(name, qtype, configured_tld)` to an
//! [`crate::Answer`].
//!
//! No I/O, no async, no upstream-server types in the visible API. The crate's
//! only caller is `LoopbackHandler` in `server.rs`, which translates the wire
//! qtype into a [`QClass`] before invoking [`Responder::answer`].

use std::sync::{Arc, RwLock};

use yerd_core::Tld;

use crate::answer::{Answer, QClass};

/// A shared, settable second TLD the responder also answers while a TLD
/// change is in flight.
///
/// Clones share one slot, so the daemon keeps a handle and arms or clears it
/// while the server task holds the responder. A poisoned lock reads as empty.
#[derive(Debug, Clone, Default)]
pub struct PendingTld(Arc<RwLock<Option<Tld>>>);

impl PendingTld {
    /// Arms (`Some`) or clears (`None`) the pending TLD.
    pub fn set(&self, tld: Option<Tld>) {
        if let Ok(mut slot) = self.0.write() {
            *slot = tld;
        }
    }

    /// The pending TLD, if one is armed.
    #[must_use]
    pub fn get(&self) -> Option<Tld> {
        self.0.read().ok().and_then(|slot| slot.clone())
    }

    /// Clears the slot only when it holds `tld`, comparing and clearing under
    /// one write lock so a concurrent `set` cannot slip in between. Returns
    /// whether it cleared.
    pub fn clear_if(&self, tld: &Tld) -> bool {
        let Ok(mut slot) = self.0.write() else {
            return false;
        };
        if slot.as_ref() == Some(tld) {
            *slot = None;
            true
        } else {
            false
        }
    }
}

/// Pure authoritative responder for the configured TLD, plus an optional
/// pending one.
pub struct Responder {
    tld: Tld,
    pending: PendingTld,
}

impl Responder {
    /// Construct a responder that answers for `tld`.
    #[must_use]
    pub fn new(tld: Tld) -> Self {
        Self::with_pending(tld, PendingTld::default())
    }

    /// Construct a responder that answers for `tld` and for whatever TLD is
    /// armed in `pending`.
    #[must_use]
    pub fn with_pending(tld: Tld, pending: PendingTld) -> Self {
        Self { tld, pending }
    }

    /// Classify a query.
    ///
    /// `name` is the query owner name (with or without a trailing dot).
    /// `qtype` is the crate-internal classification; the caller in
    /// `server.rs` translates the wire qtype → [`QClass`]. The configured TLD
    /// is tried first, then the pending one with the same rules.
    pub(crate) fn answer(&self, name: &str, qtype: QClass) -> Answer {
        match answer_for(&self.tld, name, qtype) {
            Answer::Refused => self
                .pending
                .get()
                .map_or(Answer::Refused, |pending| answer_for(&pending, name, qtype)),
            other => other,
        }
    }
}

fn answer_for(tld: &Tld, name: &str, qtype: QClass) -> Answer {
    let bytes = name.as_bytes();

    let bytes = match bytes.split_last() {
        Some((&b'.', rest)) => rest,
        _ => bytes,
    };

    let tld_bytes = tld.as_str().as_bytes();

    let is_apex = bytes.len() == tld_bytes.len() && bytes.eq_ignore_ascii_case(tld_bytes);
    let ends_in_dot_tld = bytes.len() > tld_bytes.len()
        && bytes.get(bytes.len() - tld_bytes.len() - 1) == Some(&b'.')
        && bytes
            .get(bytes.len() - tld_bytes.len()..)
            .is_some_and(|s| s.eq_ignore_ascii_case(tld_bytes));

    if !is_apex && !ends_in_dot_tld {
        return Answer::Refused;
    }

    if is_apex {
        return Answer::NoData;
    }

    if bytes.first() == Some(&b'.') {
        return Answer::NxDomain;
    }
    if bytes.windows(2).any(|w| w == b"..") {
        return Answer::NxDomain;
    }

    match qtype {
        QClass::A => Answer::Loopback4,
        QClass::Aaaa => Answer::Loopback6,
        QClass::Other => Answer::NoData,
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use super::*;

    fn r(tld: &str) -> Responder {
        Responder::new(Tld::new(tld).unwrap())
    }

    #[test]
    fn answer_table() {
        let cases: &[(&str, QClass, &str, Answer)] = &[
            ("app.test", QClass::A, "test", Answer::Loopback4),
            ("app.test", QClass::Aaaa, "test", Answer::Loopback6),
            ("app.test", QClass::Other, "test", Answer::NoData),
            ("app.test.", QClass::A, "test", Answer::Loopback4),
            ("APP.TEST", QClass::A, "test", Answer::Loopback4),
            ("a.b.c.app.test", QClass::A, "test", Answer::Loopback4),
            ("test", QClass::A, "test", Answer::NoData),
            ("test", QClass::Aaaa, "test", Answer::NoData),
            ("test", QClass::Other, "test", Answer::NoData),
            ("test.", QClass::A, "test", Answer::NoData),
            ("app.com", QClass::A, "test", Answer::Refused),
            ("app.testify", QClass::A, "test", Answer::Refused),
            ("testify", QClass::A, "test", Answer::Refused),
            ("xapp.test", QClass::A, "test", Answer::Loopback4),
            ("app.somethingtest", QClass::A, "test", Answer::Refused),
            ("", QClass::A, "test", Answer::Refused),
            (".", QClass::A, "test", Answer::Refused),
            (".test", QClass::A, "test", Answer::NxDomain),
            ("x..test", QClass::A, "test", Answer::NxDomain),
            ("app..test", QClass::A, "test", Answer::NxDomain),
            ("app.dev.local", QClass::A, "dev.local", Answer::Loopback4),
            ("dev.local", QClass::A, "dev.local", Answer::NoData),
            ("local", QClass::A, "dev.local", Answer::Refused),
            (".local", QClass::A, "dev.local", Answer::Refused),
            ("a.dev-local", QClass::A, "dev.local", Answer::Refused),
        ];

        for (idx, (name, qtype, tld, expected)) in cases.iter().enumerate() {
            let got = r(tld).answer(name, *qtype);
            assert_eq!(
                got, *expected,
                "row {idx} ({name:?} qtype={qtype:?} tld={tld:?}): expected {expected:?}, got {got:?}"
            );
        }
    }

    #[test]
    fn pending_tld_answers_until_cleared() {
        let pending = PendingTld::default();
        let responder = Responder::with_pending(Tld::new("test").unwrap(), pending.clone());
        assert_eq!(responder.answer("app.yerd", QClass::A), Answer::Refused);

        pending.set(Some(Tld::new("yerd").unwrap()));
        assert_eq!(pending.get(), Some(Tld::new("yerd").unwrap()));
        let armed: &[(&str, QClass, Answer)] = &[
            ("app.yerd", QClass::A, Answer::Loopback4),
            ("app.yerd.", QClass::Aaaa, Answer::Loopback6),
            ("yerd", QClass::A, Answer::NoData),
            ("x..yerd", QClass::A, Answer::NxDomain),
            ("app.test", QClass::A, Answer::Loopback4),
            ("app.com", QClass::A, Answer::Refused),
            ("app.yerdish", QClass::A, Answer::Refused),
        ];
        for (name, qtype, expected) in armed {
            assert_eq!(responder.answer(name, *qtype), *expected, "armed {name:?}");
        }

        pending.set(None);
        assert_eq!(pending.get(), None);
        assert_eq!(responder.answer("app.yerd", QClass::A), Answer::Refused);
        assert_eq!(responder.answer("app.test", QClass::A), Answer::Loopback4);
    }

    #[test]
    fn clear_if_clears_only_a_matching_slot() {
        let pending = PendingTld::default();
        let yerd = Tld::new("yerd").unwrap();
        assert!(!pending.clear_if(&yerd));
        pending.set(Some(yerd.clone()));
        assert!(!pending.clear_if(&Tld::new("other").unwrap()));
        assert_eq!(pending.get(), Some(yerd.clone()));
        assert!(pending.clear_if(&yerd));
        assert_eq!(pending.get(), None);
    }
}
