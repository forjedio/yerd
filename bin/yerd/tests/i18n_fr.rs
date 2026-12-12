//! Non-English CLI output. A separate test binary, so setting the process-wide
//! language cell here can never race the English assertions elsewhere.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use yerd_core::Language;

#[test]
fn language_messages_follow_the_cell_and_the_new_language() {
    yerd::i18n::init(Language::Fr);
    assert_eq!(yerd::i18n::lang(), Language::Fr);
    assert_eq!(yerd::language_current_message(), "Langue : Français (fr)");
    assert_eq!(
        yerd::language_set_message(Language::Es),
        "Idioma cambiado a Español (es)."
    );
    assert_eq!(
        yerd::language_set_message(Language::Nl),
        "Taal ingesteld op Nederlands (nl)."
    );
    assert_eq!(
        yerd::language_set_message(Language::En),
        "Language set to English (en)."
    );
    let down = yerd::ClientError::DaemonUnreachable("/tmp/yerd.sock: refused".into());
    yerd::i18n::init(Language::Fr);
    assert_eq!(
        down.user_message(),
        "le démon n'est pas en cours d'exécution : démarrez `yerdd` (/tmp/yerd.sock: refused)"
    );
    assert_eq!(
        down.to_string(),
        "daemon not running — start `yerdd` (/tmp/yerd.sock: refused)"
    );
    yerd::i18n::init(Language::Es);
    assert_eq!(
        down.user_message(),
        "el demonio no está en ejecución: inicia `yerdd` (/tmp/yerd.sock: refused)"
    );
    yerd::i18n::init(Language::Nl);
    assert_eq!(
        down.user_message(),
        "daemon draait niet: start `yerdd` (/tmp/yerd.sock: refused)"
    );
    yerd::i18n::init(Language::De);
    assert_eq!(yerd::i18n::lang(), Language::De);
    assert_eq!(yerd::language_current_message(), "Sprache: Deutsch (de)");
    assert_eq!(
        yerd::language_set_message(Language::De),
        "Sprache auf Deutsch (de) gesetzt."
    );
    assert_eq!(
        down.user_message(),
        "Daemon läuft nicht: starte `yerdd` (/tmp/yerd.sock: refused)"
    );
    yerd::i18n::init(Language::Zh);
    assert_eq!(yerd::language_current_message(), "当前语言：简体中文（zh）");
    assert_eq!(
        yerd::language_set_message(Language::Zh),
        "已将语言设为简体中文（zh）。"
    );
    assert_eq!(
        down.user_message(),
        "守护进程未运行，请启动 `yerdd`（/tmp/yerd.sock: refused）"
    );
    yerd::i18n::init(Language::En);
    assert_eq!(yerd::language_current_message(), "Language: English (en)");
    assert_eq!(down.user_message(), down.to_string());
}
