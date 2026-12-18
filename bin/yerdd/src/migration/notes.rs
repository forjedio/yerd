//! Localised text for import notes and conflicts.

use yerd_config::import::{bulk::Conflict, Unmapped, UnmappedReason};
use yerd_core::Language;
use yerd_i18n::tr;
use yerd_ipc::MigrationNote;

/// Why a setting was not imported, in `lang`.
pub(crate) fn reason_text(lang: Language, reason: &UnmappedReason) -> String {
    match reason {
        UnmappedReason::NotInProjectFile => {
            tr!(lang, "daemon-migrate-reason-not-in-project-file")
        }
        UnmappedReason::WholeHostProxy => tr!(lang, "daemon-migrate-reason-whole-host-proxy"),
        UnmappedReason::DatabaseNotCreated => {
            tr!(lang, "daemon-migrate-reason-database-not-created")
        }
        UnmappedReason::ServiceUnsupported => {
            tr!(lang, "daemon-migrate-reason-service-unsupported")
        }
        UnmappedReason::RuntimeUnsupported => {
            tr!(lang, "daemon-migrate-reason-runtime-unsupported")
        }
        UnmappedReason::ProcessFieldIgnored => {
            tr!(lang, "daemon-migrate-reason-process-field-ignored")
        }
        UnmappedReason::UnsafeValue => tr!(lang, "daemon-migrate-reason-unsafe-value"),
        UnmappedReason::InvalidValue => tr!(lang, "daemon-migrate-reason-invalid-value"),
        UnmappedReason::Claimed { by } => {
            tr!(lang, "daemon-migrate-reason-claimed", by = by.as_str())
        }
        UnmappedReason::PinFileWins => tr!(lang, "daemon-migrate-reason-pin-file-wins"),
        UnmappedReason::Conflicting => tr!(lang, "daemon-migrate-reason-conflicting"),
        UnmappedReason::ParkedAlias { folder } => {
            tr!(
                lang,
                "daemon-migrate-reason-parked-alias",
                folder = folder.as_str()
            )
        }
        UnmappedReason::Unreadable { message } => {
            tr!(
                lang,
                "daemon-migrate-reason-unreadable",
                message = message.as_str()
            )
        }
    }
}

/// The wire note for `unmapped`.
pub(crate) fn note(lang: Language, unmapped: &Unmapped) -> MigrationNote {
    MigrationNote {
        setting: unmapped.setting.clone(),
        value: unmapped.value.clone(),
        reason: reason_text(lang, &unmapped.reason),
    }
}

/// The wire notes for `unmapped`.
pub(crate) fn notes(lang: Language, unmapped: &[Unmapped]) -> Vec<MigrationNote> {
    unmapped.iter().map(|u| note(lang, u)).collect()
}

/// Why a bulk item is skipped, in `lang`.
pub(crate) fn conflict_text(lang: Language, conflict: &Conflict) -> String {
    match conflict {
        Conflict::NameTaken { by } => {
            tr!(lang, "daemon-migrate-conflict-name-taken", by = by.as_str())
        }
        Conflict::FolderMissing => tr!(lang, "daemon-migrate-conflict-folder-missing"),
        Conflict::InvalidName => tr!(lang, "daemon-migrate-conflict-invalid-name"),
        Conflict::InvalidUpstream => tr!(lang, "daemon-migrate-conflict-invalid-upstream"),
        Conflict::LinkedElsewhere => tr!(lang, "daemon-migrate-conflict-linked-elsewhere"),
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

    #[test]
    fn every_reason_and_conflict_has_text_in_every_language() {
        let reasons = [
            UnmappedReason::NotInProjectFile,
            UnmappedReason::WholeHostProxy,
            UnmappedReason::DatabaseNotCreated,
            UnmappedReason::ServiceUnsupported,
            UnmappedReason::RuntimeUnsupported,
            UnmappedReason::ProcessFieldIgnored,
            UnmappedReason::UnsafeValue,
            UnmappedReason::InvalidValue,
            UnmappedReason::Claimed { by: "shop".into() },
            UnmappedReason::PinFileWins,
            UnmappedReason::Conflicting,
            UnmappedReason::ParkedAlias {
                folder: "shop".into(),
            },
            UnmappedReason::Unreadable {
                message: "boom".into(),
            },
        ];
        let conflicts = [
            Conflict::NameTaken { by: "shop".into() },
            Conflict::FolderMissing,
            Conflict::InvalidName,
            Conflict::InvalidUpstream,
            Conflict::LinkedElsewhere,
        ];
        for lang in Language::ALL {
            for reason in &reasons {
                let text = reason_text(lang, reason);
                assert!(!text.starts_with("daemon-migrate"), "{lang:?} {text}");
            }
            for conflict in &conflicts {
                let text = conflict_text(lang, conflict);
                assert!(!text.starts_with("daemon-migrate"), "{lang:?} {text}");
            }
        }
        let claimed = reason_text(Language::En, &UnmappedReason::Claimed { by: "shop".into() });
        assert!(claimed.contains("shop"), "{claimed}");
    }
}
