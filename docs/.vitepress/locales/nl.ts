import type { DefaultTheme, UserConfig } from 'vitepress'

type Locale = NonNullable<UserConfig<DefaultTheme.Config>['locales']>[string]

// Dutch locale: translated nav, sidebars and default-theme labels for /nl/.
// Developer docs stay English, so their links are unprefixed.
export const nl: Locale = {
  label: 'Nederlands',
  lang: 'nl',
  description:
    'Een snelle, rootless en open-source lokale PHP-ontwikkelomgeving voor macOS en Linux. Serveer .test-sites via HTTP en HTTPS, gebruik per site een andere PHP-versie en beheer databases, mail en tools vanuit een kleine daemon - een alternatief voor Laravel Herd.',

  themeConfig: {
    nav: [
      { text: 'Gids', link: '/nl/guide/introduction', activeMatch: '/nl/guide/' },
      { text: 'CLI-referentie', link: '/nl/reference/cli/', activeMatch: '/nl/reference/' },
      { text: 'Vergelijken', link: '/nl/vs/', activeMatch: '/nl/vs/' },
      {
        text: 'Ontwikkelaars',
        link: '/developer/architecture',
        activeMatch: '/developer/',
      },
      {
        text: 'v2.1.x',
        items: [
          { text: 'Nieuw in 2.1.3', link: '/nl/releases/v2-1-3' },
          { text: 'Nieuw in 2.1.2', link: '/nl/releases/v2-1-2' },
          { text: 'Nieuw in 2.1.1', link: '/nl/releases/v2-1-1' },
          { text: 'Nieuw in 2.1', link: '/nl/releases/v2-1-0' },
          {
            text: 'Wijzigingslogboek',
            link: 'https://github.com/forjedio/yerd/releases',
          },
          { text: 'Bijdragen', link: '/developer/contributing' },
        ],
      },
    ],

    sidebar: {
      '/nl/guide/': [
        {
          text: 'Introductie',
          items: [
            { text: 'Wat is Yerd?', link: '/nl/guide/introduction' },
            { text: 'Aan de slag', link: '/nl/guide/getting-started' },
            { text: 'Zonder interface (servers)', link: '/nl/guide/headless' },
            { text: 'Gidsen', link: '/nl/guide/guides' },
            { text: 'Overstappen naar Yerd', link: '/nl/guide/switching-to-yerd' },
            { text: 'Importeren uit andere tools', link: '/nl/guide/importing-from-other-tools' },
            { text: 'Upgradegids', link: '/nl/guide/upgrading-from-v1' },
            { text: 'Functies', link: '/nl/guide/desktop-app' },
          ],
        },
        {
          text: 'Yerd gebruiken',
          items: [
            { text: 'Sites', link: '/nl/guide/sites' },
            { text: 'Projectbestand', link: '/nl/guide/project-file' },
            { text: "Reverse proxy's", link: '/nl/guide/proxies' },
            { text: 'Siteprocessen', link: '/nl/guide/site-processes' },
            { text: 'Git-worktrees', link: '/nl/guide/worktrees' },
            { text: 'Laravel Rust', link: '/nl/guide/laravel-rust' },
            { text: 'Laravel Go', link: '/nl/guide/laravel-go' },
            { text: 'PHP-versies', link: '/nl/guide/php-versions' },
            { text: 'Codedekking', link: '/nl/guide/code-coverage' },
            { text: 'Debuggen met Xdebug', link: '/nl/guide/xdebug' },
            { text: 'Node.js', link: '/nl/guide/node' },
            { text: 'Tools', link: '/nl/guide/tooling' },
            { text: 'Services en databases', link: '/nl/guide/services' },
            { text: 'Mail opvangen', link: '/nl/guide/mail' },
            { text: 'Insights', link: '/nl/guide/laravel-dumps' },
            { text: 'AI-agents', link: '/nl/guide/ai-agents' },
            { text: 'Sites delen', link: '/nl/guide/sharing' },
            { text: 'HTTPS en certificaten', link: '/nl/guide/https' },
            { text: 'DNS en .test-domeinen', link: '/nl/guide/dns' },
            { text: 'Verhoging en rechten', link: '/nl/guide/elevation' },
            { text: 'Toegang via localhost', link: '/nl/guide/localhost-access' },
            { text: 'Uitgaande proxy', link: '/nl/guide/corporate-networks' },
            { text: 'De daemon', link: '/nl/guide/daemon' },
            { text: 'Diagnose', link: '/nl/guide/diagnostics' },
          ],
        },
      ],

      '/nl/reference/': [
        {
          text: 'CLI-referentie',
          items: [
            { text: 'Overzicht', link: '/nl/reference/cli/' },
            { text: 'Sites', link: '/nl/reference/cli/sites' },
            { text: 'Init', link: '/nl/reference/cli/init' },
            { text: 'Domeinen', link: '/nl/reference/cli/domains' },
            { text: "Proxy's", link: '/nl/reference/cli/proxies' },
            { text: 'Routeringsregels', link: '/nl/reference/cli/routes' },
            { text: 'Response-headers', link: '/nl/reference/cli/headers' },
            { text: 'Processen', link: '/nl/reference/cli/processes' },
            { text: 'Worktrees', link: '/nl/reference/cli/worktree' },
            { text: 'Laravel Rust', link: '/nl/reference/cli/laravel-rust' },
            { text: 'Laravel Go', link: '/nl/reference/cli/laravel-go' },
            { text: 'HTTPS', link: '/nl/reference/cli/https' },
            { text: 'PHP', link: '/nl/reference/cli/php' },
            { text: 'Exec en Which', link: '/nl/reference/cli/exec' },
            { text: 'Tinker', link: '/nl/reference/cli/tinker' },
            { text: 'Dekking', link: '/nl/reference/cli/coverage' },
            { text: 'Xdebug', link: '/nl/reference/cli/xdebug' },
            { text: 'Tools', link: '/nl/reference/cli/tooling' },
            { text: 'Services', link: '/nl/reference/cli/services' },
            { text: 'Databases', link: '/nl/reference/cli/db' },
            { text: 'S3-opslag', link: '/nl/reference/cli/s3' },
            { text: 'Mail', link: '/nl/reference/cli/mail' },
            { text: 'MCP', link: '/nl/reference/cli/mcp' },
            { text: 'Delen via LAN', link: '/nl/reference/cli/lan' },
            { text: 'Netwerk', link: '/nl/reference/cli/network' },
            { text: 'Taal', link: '/nl/reference/cli/language' },
            { text: 'Tunnel', link: '/nl/reference/cli/tunnel' },
            { text: 'Diagnose', link: '/nl/reference/cli/diagnostics' },
            { text: 'Verhoging', link: '/nl/reference/cli/elevation' },
            { text: 'Daemonbeheer', link: '/nl/reference/cli/daemon' },
            { text: 'Automatisch bijwerken', link: '/nl/reference/cli/update' },
            { text: 'Verwijderen', link: '/nl/reference/cli/uninstall' },
          ],
        },
        {
          text: 'Configuratie',
          items: [
            { text: 'Configuratiebestand', link: '/nl/reference/configuration' },
            { text: 'Projectbestand (.yerd.toml)', link: '/nl/reference/project-file' },
          ],
        },
      ],
    },

    outline: { label: 'Op deze pagina' },
    docFooter: { prev: 'Vorige pagina', next: 'Volgende pagina' },
    lastUpdated: {
      text: 'Laatst bijgewerkt',
      formatOptions: { dateStyle: 'short', timeStyle: 'short', forceLocale: true },
    },
    editLink: {
      pattern: 'https://github.com/forjedio/yerd/edit/main/docs/:path',
      text: 'Bewerk deze pagina op GitHub',
    },
    footer: {
      message:
        'Een project van <a href="https://forjed.io" target="_blank" rel="noopener">Forjed</a>. Uitgebracht onder de MIT-licentie.',
      copyright: 'Copyright © 2026 Yerd',
    },
    returnToTopLabel: 'Terug naar boven',
    sidebarMenuLabel: 'Menu',
    darkModeSwitchLabel: 'Weergave',
    lightModeSwitchTitle: 'Overschakelen naar licht thema',
    darkModeSwitchTitle: 'Overschakelen naar donker thema',
    langMenuLabel: 'Taal wijzigen',
    skipToContentLabel: 'Naar de inhoud',
    notFound: {
      title: 'PAGINA NIET GEVONDEN',
      quote:
        'Maar als je niet van richting verandert en blijft zoeken, kom je misschien toch uit waar je naartoe wilt.',
      linkLabel: 'ga naar de startpagina',
      linkText: 'Terug naar de startpagina',
    },
  },
}

// Dutch labels for the local search box and modal.
export const nlSearch: DefaultTheme.LocalSearchOptions['translations'] = {
  button: {
    buttonText: 'Zoeken',
    buttonAriaLabel: 'Zoeken',
  },
  modal: {
    displayDetails: 'Gedetailleerde lijst tonen',
    resetButtonTitle: 'Zoekopdracht wissen',
    backButtonTitle: 'Zoeken sluiten',
    noResultsText: 'Geen resultaten voor',
    footer: {
      selectText: 'om te selecteren',
      selectKeyAriaLabel: 'enter',
      navigateText: 'om te navigeren',
      navigateUpKeyAriaLabel: 'pijl omhoog',
      navigateDownKeyAriaLabel: 'pijl omlaag',
      closeText: 'om te sluiten',
      closeKeyAriaLabel: 'escape',
    },
  },
}
