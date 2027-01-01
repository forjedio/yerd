import type { DefaultTheme, UserConfig } from 'vitepress'

type Locale = NonNullable<UserConfig<DefaultTheme.Config>['locales']>[string]

// French locale: translated nav, sidebars and default-theme labels for /fr/.
// Developer docs stay English, so their links are unprefixed.
export const fr: Locale = {
  label: 'Français',
  lang: 'fr',
  description:
    'Un environnement de développement PHP local rapide, sans root et open source pour macOS et Linux. Servez des sites .test en HTTP et HTTPS, utilisez une version de PHP différente par site et gérez bases de données, e-mails et outils depuis un minuscule démon - une alternative à Laravel Herd.',

  themeConfig: {
    nav: [
      { text: 'Guide', link: '/fr/guide/introduction', activeMatch: '/fr/guide/' },
      { text: 'Référence CLI', link: '/fr/reference/cli/', activeMatch: '/fr/reference/' },
      { text: 'Comparer', link: '/fr/vs/', activeMatch: '/fr/vs/' },
      {
        text: 'Développeurs',
        link: '/developer/architecture',
        activeMatch: '/developer/',
      },
      {
        text: 'v2.1.x',
        items: [
          { text: 'Nouveautés de la 2.1.3', link: '/fr/releases/v2-1-3' },
          { text: 'Nouveautés de la 2.1.2', link: '/fr/releases/v2-1-2' },
          { text: 'Nouveautés de la 2.1.1', link: '/fr/releases/v2-1-1' },
          { text: 'Nouveautés de la 2.1', link: '/fr/releases/v2-1-0' },
          {
            text: 'Journal des modifications',
            link: 'https://github.com/forjedio/yerd/releases',
          },
          { text: 'Contribuer', link: '/developer/contributing' },
        ],
      },
    ],

    sidebar: {
      '/fr/guide/': [
        {
          text: 'Introduction',
          items: [
            { text: "Qu'est-ce que Yerd ?", link: '/fr/guide/introduction' },
            { text: 'Premiers pas', link: '/fr/guide/getting-started' },
            { text: 'Sans interface (serveurs)', link: '/fr/guide/headless' },
            { text: 'Guides', link: '/fr/guide/guides' },
            { text: 'Passer à Yerd', link: '/fr/guide/switching-to-yerd' },
            { text: "Importer depuis d'autres outils", link: '/fr/guide/importing-from-other-tools' },
            { text: 'Guide de mise à niveau', link: '/fr/guide/upgrading-from-v1' },
            { text: 'Fonctionnalités', link: '/fr/guide/desktop-app' },
          ],
        },
        {
          text: 'Utiliser Yerd',
          items: [
            { text: 'Sites', link: '/fr/guide/sites' },
            { text: 'Fichier de projet', link: '/fr/guide/project-file' },
            { text: 'Proxys inverses', link: '/fr/guide/proxies' },
            { text: 'Processus des sites', link: '/fr/guide/site-processes' },
            { text: 'Worktrees Git', link: '/fr/guide/worktrees' },
            { text: 'Laravel Rust', link: '/fr/guide/laravel-rust' },
            { text: 'Laravel Go', link: '/fr/guide/laravel-go' },
            { text: 'Versions de PHP', link: '/fr/guide/php-versions' },
            { text: 'Couverture de code', link: '/fr/guide/code-coverage' },
            { text: 'Déboguer avec Xdebug', link: '/fr/guide/xdebug' },
            { text: 'Node.js', link: '/fr/guide/node' },
            { text: 'Outils', link: '/fr/guide/tooling' },
            { text: 'Services et bases de données', link: '/fr/guide/services' },
            { text: 'Capture des e-mails', link: '/fr/guide/mail' },
            { text: 'Insights', link: '/fr/guide/laravel-dumps' },
            { text: 'Agents IA', link: '/fr/guide/ai-agents' },
            { text: 'Partager des sites', link: '/fr/guide/sharing' },
            { text: 'HTTPS et certificats', link: '/fr/guide/https' },
            { text: 'DNS et domaines .test', link: '/fr/guide/dns' },
            { text: 'Élévation et privilèges', link: '/fr/guide/elevation' },
            { text: 'Accès localhost', link: '/fr/guide/localhost-access' },
            { text: 'Proxy sortant', link: '/fr/guide/corporate-networks' },
            { text: 'Le démon', link: '/fr/guide/daemon' },
            { text: 'Diagnostic', link: '/fr/guide/diagnostics' },
          ],
        },
      ],

      '/fr/reference/': [
        {
          text: 'Référence CLI',
          items: [
            { text: 'Aperçu', link: '/fr/reference/cli/' },
            { text: 'Sites', link: '/fr/reference/cli/sites' },
            { text: 'Init', link: '/fr/reference/cli/init' },
            { text: 'Domaines', link: '/fr/reference/cli/domains' },
            { text: 'Proxys', link: '/fr/reference/cli/proxies' },
            { text: 'Règles de routage', link: '/fr/reference/cli/routes' },
            { text: 'En-têtes de réponse', link: '/fr/reference/cli/headers' },
            { text: 'Processus', link: '/fr/reference/cli/processes' },
            { text: 'Worktrees', link: '/fr/reference/cli/worktree' },
            { text: 'Laravel Rust', link: '/fr/reference/cli/laravel-rust' },
            { text: 'Laravel Go', link: '/fr/reference/cli/laravel-go' },
            { text: 'HTTPS', link: '/fr/reference/cli/https' },
            { text: 'PHP', link: '/fr/reference/cli/php' },
            { text: 'Exec et Which', link: '/fr/reference/cli/exec' },
            { text: 'Tinker', link: '/fr/reference/cli/tinker' },
            { text: 'Couverture', link: '/fr/reference/cli/coverage' },
            { text: 'Xdebug', link: '/fr/reference/cli/xdebug' },
            { text: 'Outils', link: '/fr/reference/cli/tooling' },
            { text: 'Services', link: '/fr/reference/cli/services' },
            { text: 'Bases de données', link: '/fr/reference/cli/db' },
            { text: 'Stockage S3', link: '/fr/reference/cli/s3' },
            { text: 'E-mails', link: '/fr/reference/cli/mail' },
            { text: 'MCP', link: '/fr/reference/cli/mcp' },
            { text: 'Partage LAN', link: '/fr/reference/cli/lan' },
            { text: 'Réseau', link: '/fr/reference/cli/network' },
            { text: 'Langue', link: '/fr/reference/cli/language' },
            { text: 'Tunnel', link: '/fr/reference/cli/tunnel' },
            { text: 'Diagnostic', link: '/fr/reference/cli/diagnostics' },
            { text: 'Élévation', link: '/fr/reference/cli/elevation' },
            { text: 'Contrôle du démon', link: '/fr/reference/cli/daemon' },
            { text: 'Mise à jour automatique', link: '/fr/reference/cli/update' },
            { text: 'Désinstallation', link: '/fr/reference/cli/uninstall' },
          ],
        },
        {
          text: 'Configuration',
          items: [
            { text: 'Fichier de configuration', link: '/fr/reference/configuration' },
            { text: 'Fichier de projet (.yerd.toml)', link: '/fr/reference/project-file' },
          ],
        },
      ],
    },

    outline: { label: 'Sur cette page' },
    docFooter: { prev: 'Page précédente', next: 'Page suivante' },
    lastUpdated: {
      text: 'Dernière mise à jour',
      formatOptions: { dateStyle: 'short', timeStyle: 'short', forceLocale: true },
    },
    editLink: {
      pattern: 'https://github.com/forjedio/yerd/edit/main/docs/:path',
      text: 'Modifier cette page sur GitHub',
    },
    footer: {
      message:
        'Un projet <a href="https://forjed.io" target="_blank" rel="noopener">Forjed</a>. Publié sous licence MIT.',
      copyright: 'Copyright © 2026 Yerd',
    },
    returnToTopLabel: 'Retour en haut',
    sidebarMenuLabel: 'Menu',
    darkModeSwitchLabel: 'Apparence',
    lightModeSwitchTitle: 'Passer au thème clair',
    darkModeSwitchTitle: 'Passer au thème sombre',
    langMenuLabel: 'Changer de langue',
    skipToContentLabel: 'Aller au contenu',
    notFound: {
      title: 'PAGE INTROUVABLE',
      quote:
        'Mais si vous ne changez pas de direction et que vous continuez à chercher, vous finirez peut-être par arriver là où vous allez.',
      linkLabel: "aller à l'accueil",
      linkText: "Retour à l'accueil",
    },
  },
}

// French labels for the local search box and modal.
export const frSearch: DefaultTheme.LocalSearchOptions['translations'] = {
  button: {
    buttonText: 'Rechercher',
    buttonAriaLabel: 'Rechercher',
  },
  modal: {
    displayDetails: 'Afficher la liste détaillée',
    resetButtonTitle: 'Réinitialiser la recherche',
    backButtonTitle: 'Fermer la recherche',
    noResultsText: 'Aucun résultat pour',
    footer: {
      selectText: 'pour sélectionner',
      selectKeyAriaLabel: 'entrée',
      navigateText: 'pour naviguer',
      navigateUpKeyAriaLabel: 'flèche vers le haut',
      navigateDownKeyAriaLabel: 'flèche vers le bas',
      closeText: 'pour fermer',
      closeKeyAriaLabel: 'échap',
    },
  },
}
