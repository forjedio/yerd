//! Non-English output of `yerd init` and `yerd processes`. A separate test
//! binary, so setting the process-wide language cell here can never race the
//! English assertions elsewhere.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

use std::io;

use yerd::init_cmd::{confirm_processes, DraftInfo, Prompter};
use yerd_core::Language;
use yerd_ipc::SiteProcessSpec;

#[derive(Default)]
struct Recorder {
    asked: Vec<String>,
    said: Vec<String>,
}

impl Prompter for Recorder {
    fn ask(&mut self, label: &str, _default: &str) -> io::Result<String> {
        self.asked.push(label.to_owned());
        Ok(String::new())
    }

    fn confirm(&mut self, label: &str, _default: bool) -> io::Result<bool> {
        self.asked.push(label.to_owned());
        Ok(true)
    }

    fn say(&mut self, text: &str) -> io::Result<()> {
        self.said.push(text.to_owned());
        Ok(())
    }
}

fn spec(name: &str) -> SiteProcessSpec {
    SiteProcessSpec {
        name: name.to_owned(),
        command: "npm run dev".to_owned(),
        cwd: None,
        kind: yerd_core::site_process::ProcessKind::Daemon,
        mode: yerd_core::site_process::ProcessMode::OnRequest,
        readiness: None,
        stop_signal: yerd_core::site_process::StopSignal::Term,
        stop_grace_secs: None,
    }
}

#[test]
fn init_and_processes_render_in_french_spanish_and_dutch() {
    yerd::i18n::init(Language::Fr);
    let draft = DraftInfo {
        file: ".yerd.toml".into(),
        exists: true,
        site: None,
        contents: String::new(),
        processes: vec![spec("vite")],
        processes_digest: Some("sha256:abc".to_owned()),
        processes_trusted: false,
    };
    let mut p = Recorder::default();
    assert!(confirm_processes(&mut p, &draft, true).unwrap().is_some());
    assert_eq!(
        p.said[0],
        ".yerd.toml définit 1 commande que Yerd exécutera pour ce site sous votre utilisateur :"
    );
    assert!(p
        .said
        .contains(&"  vite (daemon, on_request, dans la racine du site)".to_owned()));
    assert_eq!(
        p.asked,
        vec!["Autoriser l'exécution de ces commandes pour ce site ?".to_owned()]
    );
    assert_eq!(
        yerd::processes_cmd::format_site_processes(&[], None),
        "aucun processus configuré"
    );
    assert_eq!(
        yerd::processes_cmd::parse_count("0").unwrap_err(),
        "doit être supérieur à zéro"
    );

    yerd::i18n::init(Language::Es);
    let mut two = draft.clone();
    two.processes.push(spec("queue"));
    let mut p = Recorder::default();
    confirm_processes(&mut p, &two, true).unwrap();
    assert_eq!(
        p.said[0],
        ".yerd.toml define 2 comandos que Yerd ejecutará para este sitio con tu usuario:"
    );
    assert_eq!(
        yerd::processes_cmd::format_logs(&[]),
        "no hay salida de registro"
    );

    yerd::i18n::init(Language::Nl);
    let mut p = Recorder::default();
    confirm_processes(&mut p, &two, true).unwrap();
    assert_eq!(
        p.said[0],
        ".yerd.toml definieert 2 opdrachten die Yerd voor deze site onder jouw gebruiker uitvoert:"
    );
    assert_eq!(yerd::processes_cmd::format_logs(&[]), "geen loguitvoer");

    yerd::i18n::init(Language::De);
    let mut p = Recorder::default();
    confirm_processes(&mut p, &draft, true).unwrap();
    assert_eq!(
        p.said[0],
        ".yerd.toml definiert 1 Befehl, den Yerd für diese Site unter deinem Benutzer ausführt:"
    );
    assert!(p
        .said
        .contains(&"  vite (daemon, on_request, in dem Site-Stammverzeichnis)".to_owned()));
    assert_eq!(
        yerd::processes_cmd::format_site_processes(&[], None),
        "keine Prozesse konfiguriert"
    );
    yerd::i18n::init(Language::En);
}
