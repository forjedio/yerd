import type { DefaultTheme, UserConfig } from 'vitepress'

type Locale = NonNullable<UserConfig<DefaultTheme.Config>['locales']>[string]

// Spanish locale: translated nav, sidebars and default-theme labels for /es/.
// Developer docs stay English, so their links are unprefixed.
export const es: Locale = {
  label: 'Español',
  lang: 'es',
  description:
    'Un entorno de desarrollo PHP local rápido, sin root y de código abierto para macOS y Linux. Sirve sitios .test por HTTP y HTTPS, usa una versión de PHP distinta en cada sitio y gestiona bases de datos, correo y herramientas desde un pequeño demonio - una alternativa a Laravel Herd.',

  themeConfig: {
    nav: [
      { text: 'Guía', link: '/es/guide/introduction', activeMatch: '/es/guide/' },
      { text: 'Referencia CLI', link: '/es/reference/cli/', activeMatch: '/es/reference/' },
      { text: 'Comparar', link: '/es/vs/', activeMatch: '/es/vs/' },
      {
        text: 'Desarrolladores',
        link: '/developer/architecture',
        activeMatch: '/developer/',
      },
      {
        text: 'v2.1.x',
        items: [
          { text: 'Novedades de la 2.1.3', link: '/es/releases/v2-1-3' },
          { text: 'Novedades de la 2.1.2', link: '/es/releases/v2-1-2' },
          { text: 'Novedades de la 2.1.1', link: '/es/releases/v2-1-1' },
          { text: 'Novedades de la 2.1', link: '/es/releases/v2-1-0' },
          {
            text: 'Registro de cambios',
            link: 'https://github.com/forjedio/yerd/releases',
          },
          { text: 'Contribuir', link: '/developer/contributing' },
        ],
      },
    ],

    sidebar: {
      '/es/guide/': [
        {
          text: 'Introducción',
          items: [
            { text: '¿Qué es Yerd?', link: '/es/guide/introduction' },
            { text: 'Primeros pasos', link: '/es/guide/getting-started' },
            { text: 'Sin interfaz (servidores)', link: '/es/guide/headless' },
            { text: 'Guías', link: '/es/guide/guides' },
            { text: 'Cambiar a Yerd', link: '/es/guide/switching-to-yerd' },
            { text: 'Importar desde otras herramientas', link: '/es/guide/importing-from-other-tools' },
            { text: 'Guía de actualización', link: '/es/guide/upgrading-from-v1' },
            { text: 'Funciones', link: '/es/guide/desktop-app' },
          ],
        },
        {
          text: 'Usar Yerd',
          items: [
            { text: 'Sitios', link: '/es/guide/sites' },
            { text: 'Archivo de proyecto', link: '/es/guide/project-file' },
            { text: 'Proxies inversos', link: '/es/guide/proxies' },
            { text: 'Procesos del sitio', link: '/es/guide/site-processes' },
            { text: 'Worktrees de Git', link: '/es/guide/worktrees' },
            { text: 'Laravel Rust', link: '/es/guide/laravel-rust' },
            { text: 'Laravel Go', link: '/es/guide/laravel-go' },
            { text: 'Versiones de PHP', link: '/es/guide/php-versions' },
            { text: 'Cobertura de código', link: '/es/guide/code-coverage' },
            { text: 'Depurar con Xdebug', link: '/es/guide/xdebug' },
            { text: 'Node.js', link: '/es/guide/node' },
            { text: 'Herramientas', link: '/es/guide/tooling' },
            { text: 'Servicios y bases de datos', link: '/es/guide/services' },
            { text: 'Captura de correo', link: '/es/guide/mail' },
            { text: 'Insights', link: '/es/guide/laravel-dumps' },
            { text: 'Agentes de IA', link: '/es/guide/ai-agents' },
            { text: 'Compartir sitios', link: '/es/guide/sharing' },
            { text: 'HTTPS y certificados', link: '/es/guide/https' },
            { text: 'DNS y dominios .test', link: '/es/guide/dns' },
            { text: 'Elevación y privilegios', link: '/es/guide/elevation' },
            { text: 'Acceso a localhost', link: '/es/guide/localhost-access' },
            { text: 'Proxy saliente', link: '/es/guide/corporate-networks' },
            { text: 'El demonio', link: '/es/guide/daemon' },
            { text: 'Diagnóstico', link: '/es/guide/diagnostics' },
          ],
        },
      ],

      '/es/reference/': [
        {
          text: 'Referencia CLI',
          items: [
            { text: 'Resumen', link: '/es/reference/cli/' },
            { text: 'Sitios', link: '/es/reference/cli/sites' },
            { text: 'Init', link: '/es/reference/cli/init' },
            { text: 'Dominios', link: '/es/reference/cli/domains' },
            { text: 'Proxies', link: '/es/reference/cli/proxies' },
            { text: 'Reglas de enrutamiento', link: '/es/reference/cli/routes' },
            { text: 'Encabezados de respuesta', link: '/es/reference/cli/headers' },
            { text: 'Procesos', link: '/es/reference/cli/processes' },
            { text: 'Worktrees', link: '/es/reference/cli/worktree' },
            { text: 'Laravel Rust', link: '/es/reference/cli/laravel-rust' },
            { text: 'Laravel Go', link: '/es/reference/cli/laravel-go' },
            { text: 'HTTPS', link: '/es/reference/cli/https' },
            { text: 'PHP', link: '/es/reference/cli/php' },
            { text: 'Exec y Which', link: '/es/reference/cli/exec' },
            { text: 'Tinker', link: '/es/reference/cli/tinker' },
            { text: 'Cobertura', link: '/es/reference/cli/coverage' },
            { text: 'Xdebug', link: '/es/reference/cli/xdebug' },
            { text: 'Herramientas', link: '/es/reference/cli/tooling' },
            { text: 'Servicios', link: '/es/reference/cli/services' },
            { text: 'Bases de datos', link: '/es/reference/cli/db' },
            { text: 'Almacenamiento S3', link: '/es/reference/cli/s3' },
            { text: 'Correo', link: '/es/reference/cli/mail' },
            { text: 'MCP', link: '/es/reference/cli/mcp' },
            { text: 'Compartir en LAN', link: '/es/reference/cli/lan' },
            { text: 'Red', link: '/es/reference/cli/network' },
            { text: 'Idioma', link: '/es/reference/cli/language' },
            { text: 'Túnel', link: '/es/reference/cli/tunnel' },
            { text: 'Diagnóstico', link: '/es/reference/cli/diagnostics' },
            { text: 'Elevación', link: '/es/reference/cli/elevation' },
            { text: 'Control del demonio', link: '/es/reference/cli/daemon' },
            { text: 'Autoactualización', link: '/es/reference/cli/update' },
            { text: 'Desinstalar', link: '/es/reference/cli/uninstall' },
          ],
        },
        {
          text: 'Configuración',
          items: [
            { text: 'Archivo de configuración', link: '/es/reference/configuration' },
            { text: 'Archivo de proyecto (.yerd.toml)', link: '/es/reference/project-file' },
          ],
        },
      ],
    },

    outline: { label: 'En esta página' },
    docFooter: { prev: 'Página anterior', next: 'Página siguiente' },
    lastUpdated: {
      text: 'Última actualización',
      formatOptions: { dateStyle: 'short', timeStyle: 'short', forceLocale: true },
    },
    editLink: {
      pattern: 'https://github.com/forjedio/yerd/edit/main/docs/:path',
      text: 'Editar esta página en GitHub',
    },
    footer: {
      message:
        'Un proyecto de <a href="https://forjed.io" target="_blank" rel="noopener">Forjed</a>. Publicado bajo la licencia MIT.',
      copyright: 'Copyright © 2026 Yerd',
    },
    returnToTopLabel: 'Volver arriba',
    sidebarMenuLabel: 'Menú',
    darkModeSwitchLabel: 'Apariencia',
    lightModeSwitchTitle: 'Cambiar al tema claro',
    darkModeSwitchTitle: 'Cambiar al tema oscuro',
    langMenuLabel: 'Cambiar idioma',
    skipToContentLabel: 'Saltar al contenido',
    notFound: {
      title: 'PÁGINA NO ENCONTRADA',
      quote:
        'Pero si no cambias de dirección y sigues buscando, puede que acabes llegando a donde vas.',
      linkLabel: 'ir al inicio',
      linkText: 'Volver al inicio',
    },
  },
}

// Spanish labels for the local search box and modal.
export const esSearch: DefaultTheme.LocalSearchOptions['translations'] = {
  button: {
    buttonText: 'Buscar',
    buttonAriaLabel: 'Buscar',
  },
  modal: {
    displayDetails: 'Mostrar lista detallada',
    resetButtonTitle: 'Restablecer búsqueda',
    backButtonTitle: 'Cerrar búsqueda',
    noResultsText: 'No hay resultados para',
    footer: {
      selectText: 'para seleccionar',
      selectKeyAriaLabel: 'intro',
      navigateText: 'para navegar',
      navigateUpKeyAriaLabel: 'flecha arriba',
      navigateDownKeyAriaLabel: 'flecha abajo',
      closeText: 'para cerrar',
      closeKeyAriaLabel: 'escape',
    },
  },
}
