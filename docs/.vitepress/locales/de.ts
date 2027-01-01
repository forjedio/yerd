import type { DefaultTheme, UserConfig } from 'vitepress'

type Locale = NonNullable<UserConfig<DefaultTheme.Config>['locales']>[string]

// German locale: translated nav, sidebars and default-theme labels for /de/.
// Developer docs stay English, so their links are unprefixed.
export const de: Locale = {
  label: 'Deutsch',
  lang: 'de',
  description:
    'Eine schnelle, rootlose Open-Source-Umgebung für die lokale PHP-Entwicklung unter macOS und Linux. Stelle .test-Sites über HTTP und HTTPS bereit, nutze pro Site eine eigene PHP-Version und verwalte Datenbanken, E-Mails und Werkzeuge über einen winzigen Daemon - eine Alternative zu Laravel Herd.',

  themeConfig: {
    nav: [
      { text: 'Handbuch', link: '/de/guide/introduction', activeMatch: '/de/guide/' },
      { text: 'CLI-Referenz', link: '/de/reference/cli/', activeMatch: '/de/reference/' },
      { text: 'Vergleich', link: '/de/vs/', activeMatch: '/de/vs/' },
      {
        text: 'Entwickler',
        link: '/developer/architecture',
        activeMatch: '/developer/',
      },
      {
        text: 'v2.1.x',
        items: [
          { text: 'Neu in 2.1.3', link: '/de/releases/v2-1-3' },
          { text: 'Neu in 2.1.2', link: '/de/releases/v2-1-2' },
          { text: 'Neu in 2.1.1', link: '/de/releases/v2-1-1' },
          { text: 'Neu in 2.1', link: '/de/releases/v2-1-0' },
          {
            text: 'Änderungsprotokoll',
            link: 'https://github.com/forjedio/yerd/releases',
          },
          { text: 'Mitwirken', link: '/developer/contributing' },
        ],
      },
    ],

    sidebar: {
      '/de/guide/': [
        {
          text: 'Einführung',
          items: [
            { text: 'Was ist Yerd?', link: '/de/guide/introduction' },
            { text: 'Erste Schritte', link: '/de/guide/getting-started' },
            { text: 'Ohne Oberfläche (Server)', link: '/de/guide/headless' },
            { text: 'Anleitungen', link: '/de/guide/guides' },
            { text: 'Umstieg auf Yerd', link: '/de/guide/switching-to-yerd' },
            { text: 'Aus anderen Tools importieren', link: '/de/guide/importing-from-other-tools' },
            { text: 'Upgrade-Anleitung', link: '/de/guide/upgrading-from-v1' },
            { text: 'Funktionen', link: '/de/guide/desktop-app' },
          ],
        },
        {
          text: 'Yerd verwenden',
          items: [
            { text: 'Sites', link: '/de/guide/sites' },
            { text: 'Projektdatei', link: '/de/guide/project-file' },
            { text: 'Reverse-Proxys', link: '/de/guide/proxies' },
            { text: 'Site-Prozesse', link: '/de/guide/site-processes' },
            { text: 'Git-Worktrees', link: '/de/guide/worktrees' },
            { text: 'Laravel Rust', link: '/de/guide/laravel-rust' },
            { text: 'Laravel Go', link: '/de/guide/laravel-go' },
            { text: 'PHP-Versionen', link: '/de/guide/php-versions' },
            { text: 'Code-Coverage', link: '/de/guide/code-coverage' },
            { text: 'Debuggen mit Xdebug', link: '/de/guide/xdebug' },
            { text: 'Node.js', link: '/de/guide/node' },
            { text: 'Werkzeuge', link: '/de/guide/tooling' },
            { text: 'Dienste und Datenbanken', link: '/de/guide/services' },
            { text: 'E-Mail-Erfassung', link: '/de/guide/mail' },
            { text: 'Insights', link: '/de/guide/laravel-dumps' },
            { text: 'KI-Agenten', link: '/de/guide/ai-agents' },
            { text: 'Sites teilen', link: '/de/guide/sharing' },
            { text: 'HTTPS und Zertifikate', link: '/de/guide/https' },
            { text: 'DNS und .test-Domains', link: '/de/guide/dns' },
            { text: 'Rechteerhöhung und Berechtigungen', link: '/de/guide/elevation' },
            { text: 'Localhost-Zugriff', link: '/de/guide/localhost-access' },
            { text: 'Ausgehender Proxy', link: '/de/guide/corporate-networks' },
            { text: 'Der Daemon', link: '/de/guide/daemon' },
            { text: 'Diagnose', link: '/de/guide/diagnostics' },
          ],
        },
      ],

      '/de/reference/': [
        {
          text: 'CLI-Referenz',
          items: [
            { text: 'Übersicht', link: '/de/reference/cli/' },
            { text: 'Sites', link: '/de/reference/cli/sites' },
            { text: 'Init', link: '/de/reference/cli/init' },
            { text: 'Domains', link: '/de/reference/cli/domains' },
            { text: 'Proxys', link: '/de/reference/cli/proxies' },
            { text: 'Routing-Regeln', link: '/de/reference/cli/routes' },
            { text: 'Antwort-Header', link: '/de/reference/cli/headers' },
            { text: 'Prozesse', link: '/de/reference/cli/processes' },
            { text: 'Worktrees', link: '/de/reference/cli/worktree' },
            { text: 'Laravel Rust', link: '/de/reference/cli/laravel-rust' },
            { text: 'Laravel Go', link: '/de/reference/cli/laravel-go' },
            { text: 'HTTPS', link: '/de/reference/cli/https' },
            { text: 'PHP', link: '/de/reference/cli/php' },
            { text: 'Exec und Which', link: '/de/reference/cli/exec' },
            { text: 'Tinker', link: '/de/reference/cli/tinker' },
            { text: 'Coverage', link: '/de/reference/cli/coverage' },
            { text: 'Xdebug', link: '/de/reference/cli/xdebug' },
            { text: 'Werkzeuge', link: '/de/reference/cli/tooling' },
            { text: 'Dienste', link: '/de/reference/cli/services' },
            { text: 'Datenbanken', link: '/de/reference/cli/db' },
            { text: 'S3-Speicher', link: '/de/reference/cli/s3' },
            { text: 'E-Mails', link: '/de/reference/cli/mail' },
            { text: 'MCP', link: '/de/reference/cli/mcp' },
            { text: 'LAN-Freigabe', link: '/de/reference/cli/lan' },
            { text: 'Netzwerk', link: '/de/reference/cli/network' },
            { text: 'Sprache', link: '/de/reference/cli/language' },
            { text: 'Tunnel', link: '/de/reference/cli/tunnel' },
            { text: 'Diagnose', link: '/de/reference/cli/diagnostics' },
            { text: 'Rechteerhöhung', link: '/de/reference/cli/elevation' },
            { text: 'Daemon-Steuerung', link: '/de/reference/cli/daemon' },
            { text: 'Selbstaktualisierung', link: '/de/reference/cli/update' },
            { text: 'Deinstallation', link: '/de/reference/cli/uninstall' },
          ],
        },
        {
          text: 'Konfiguration',
          items: [
            { text: 'Konfigurationsdatei', link: '/de/reference/configuration' },
            { text: 'Projektdatei (.yerd.toml)', link: '/de/reference/project-file' },
          ],
        },
      ],
    },

    outline: { label: 'Auf dieser Seite' },
    docFooter: { prev: 'Vorherige Seite', next: 'Nächste Seite' },
    lastUpdated: {
      text: 'Zuletzt aktualisiert',
      formatOptions: { dateStyle: 'short', timeStyle: 'short', forceLocale: true },
    },
    editLink: {
      pattern: 'https://github.com/forjedio/yerd/edit/main/docs/:path',
      text: 'Diese Seite auf GitHub bearbeiten',
    },
    footer: {
      message:
        'Ein Projekt von <a href="https://forjed.io" target="_blank" rel="noopener">Forjed</a>. Veröffentlicht unter der MIT-Lizenz.',
      copyright: 'Copyright © 2026 Yerd',
    },
    returnToTopLabel: 'Nach oben',
    sidebarMenuLabel: 'Menü',
    darkModeSwitchLabel: 'Darstellung',
    lightModeSwitchTitle: 'Zum hellen Design wechseln',
    darkModeSwitchTitle: 'Zum dunklen Design wechseln',
    langMenuLabel: 'Sprache ändern',
    skipToContentLabel: 'Zum Inhalt springen',
    notFound: {
      title: 'SEITE NICHT GEFUNDEN',
      quote:
        'Aber wenn du die Richtung nicht änderst und weitersuchst, kommst du vielleicht doch dort an, wo du hinwillst.',
      linkLabel: 'zur Startseite',
      linkText: 'Zurück zur Startseite',
    },
  },
}

// German labels for the local search box and modal.
export const deSearch: DefaultTheme.LocalSearchOptions['translations'] = {
  button: {
    buttonText: 'Suchen',
    buttonAriaLabel: 'Suchen',
  },
  modal: {
    displayDetails: 'Detaillierte Liste anzeigen',
    resetButtonTitle: 'Suche zurücksetzen',
    backButtonTitle: 'Suche schließen',
    noResultsText: 'Keine Ergebnisse für',
    footer: {
      selectText: 'zum Auswählen',
      selectKeyAriaLabel: 'Eingabe',
      navigateText: 'zum Navigieren',
      navigateUpKeyAriaLabel: 'Pfeil nach oben',
      navigateDownKeyAriaLabel: 'Pfeil nach unten',
      closeText: 'zum Schließen',
      closeKeyAriaLabel: 'Escape',
    },
  },
}
