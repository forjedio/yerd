import { withMermaid } from 'vitepress-plugin-mermaid'
import llmstxt from 'vitepress-plugin-llms'
import { de, deSearch } from './locales/de'
import { es, esSearch } from './locales/es'
import { fr, frSearch } from './locales/fr'
import { nl, nlSearch } from './locales/nl'
import { zh, zhSearch } from './locales/zh'

// Shared SEO strings (reused for the meta description, social cards, and the
// per-page tags injected by `transformPageData`).
const SITE_TITLE = 'Yerd - Local PHP development environment for macOS & Linux'
const SITE_DESCRIPTION =
  'A fast, rootless, open-source local PHP development environment for macOS and Linux. Serve .test sites over HTTP and HTTPS, run a different PHP version per site, and manage databases, mail, and tooling from one tiny daemon - a Laravel Herd alternative.'
// The query string busts social-platform caches; bump it whenever the card changes.
const OG_IMAGE = 'https://yerd.app/images/social-card.png?v=2'

// The site's languages: English at the root, French, Spanish, Dutch, German and
// Simplified Chinese under a prefix that mirrors the English path (`/fr/guide/sites` for `/guide/sites`).
const LOCALES = [
  { key: 'root', prefix: '', hreflang: 'en' },
  { key: 'fr', prefix: 'fr/', hreflang: 'fr' },
  { key: 'es', prefix: 'es/', hreflang: 'es' },
  { key: 'nl', prefix: 'nl/', hreflang: 'nl' },
  { key: 'de', prefix: 'de/', hreflang: 'de' },
  { key: 'zh', prefix: 'zh/', hreflang: 'zh-Hans' },
]

// Sitemap hreflang codes, keyed by each locale's `lang`.
const HREFLANG: Record<string, string> = { 'en-US': 'en', fr: 'fr', es: 'es', nl: 'nl', de: 'de', 'zh-Hans': 'zh-Hans' }

// Name of the "Compare" breadcrumb on the /vs/ pages, per locale.
const COMPARE_CRUMB: Record<string, string> = {
  root: 'Compare',
  fr: 'Comparer',
  es: 'Comparar',
  nl: 'Vergelijken',
  de: 'Vergleich',
  zh: '对比',
}

// Code-copy button title for the non-English locales (VitePress has one
// global title, rendered as `title="Copy Code"`).
const COPY_CODE_TITLE: Record<string, string> = {
  fr: 'Copier le code',
  es: 'Copiar código',
  nl: 'Code kopiëren',
  de: 'Code kopieren',
  zh: '复制代码',
}

// Splits a source path into its locale key and the path below the prefix.
function splitLocale(rel: string): { key: string; base: string } {
  const locale = LOCALES.find((l) => l.prefix !== '' && rel.startsWith(l.prefix))
  return locale
    ? { key: locale.key, base: rel.slice(locale.prefix.length) }
    : { key: 'root', base: rel }
}

// Absolute clean URL of a page from its locale prefix and base source path.
function pageUrl(prefix: string, base: string): string {
  const path = base.replace(/(^|\/)index\.md$/, '$1').replace(/\.md$/, '')
  return `https://yerd.app/${prefix}${path}`
}

// Rich-result data for the "Yerd vs X" pages: their FAQ as an FAQPage, and a
// breadcrumb trail back through the locale's /vs/ hub.
function compareStructuredData(
  pageData: { title: string; frontmatter: Record<string, any> },
  canonical: string,
  key: string,
  prefix: string,
): [string, Record<string, string>, string][] {
  const ld = (data: object): [string, Record<string, string>, string] => [
    'script',
    { type: 'application/ld+json' },
    JSON.stringify({ '@context': 'https://schema.org', ...data }),
  ]
  const crumbs = [
    { name: 'Yerd', item: `https://yerd.app/${prefix}` },
    { name: COMPARE_CRUMB[key], item: `https://yerd.app/${prefix}vs/` },
  ]
  if (canonical !== `https://yerd.app/${prefix}vs/`) {
    crumbs.push({ name: pageData.title, item: canonical })
  }
  const tags = [
    ld({
      '@type': 'BreadcrumbList',
      itemListElement: crumbs.map((c, i) => ({ '@type': 'ListItem', position: i + 1, ...c })),
    }),
  ]
  const faq: { q: string; a: string }[] = pageData.frontmatter.faq?.items ?? []
  if (faq.length > 0) {
    tags.push(
      ld({
        '@type': 'FAQPage',
        mainEntity: faq.map(({ q, a }) => ({
          '@type': 'Question',
          name: q,
          acceptedAnswer: { '@type': 'Answer', text: a },
        })),
      }),
    )
  }
  return tags
}

// Site config for the Yerd documentation (https://yerd.app).
// Run with `npm run dev` from the `docs/` directory.
// Wrapped with withMermaid so ```mermaid code blocks render as responsive SVG.
export default withMermaid({
  title: 'Yerd',
  description: SITE_DESCRIPTION,
  lang: 'en-US',

  // English stays at the root; fr/es/nl/de/zh pages live under docs/fr,
  // docs/es, docs/nl, docs/de and docs/zh.
  locales: {
    root: { label: 'English', lang: 'en-US' },
    fr,
    es,
    nl,
    de,
    zh,
  },

  // Canonical host for the generated sitemap and absolute URLs. VitePress
  // groups each page with its translations; `transformItems` maps their
  // `lang` to hreflang codes and adds x-default. Items in a group share one
  // `links` array, so each item gets a fresh copy instead of a mutation.
  sitemap: {
    hostname: 'https://yerd.app',
    transformItems(items) {
      return items.map((item) => {
        if (!item.links) return item
        const en = item.links.find((l) => l.lang === 'en-US')
        return {
          ...item,
          links: [
            ...item.links.map((l) => ({ ...l, lang: HREFLANG[l.lang] ?? l.lang })),
            ...(en ? [{ lang: 'x-default', url: en.url }] : []),
          ],
        }
      })
    },
  },

  // Clean URLs (`/guide/getting-started` instead of `.html`).
  cleanUrls: true,
  lastUpdated: true,

  head: [
    ['link', { rel: 'icon', type: 'image/svg+xml', href: '/favicon.svg' }],
    ['meta', { name: 'theme-color', content: '#3a63ee' }],
    // The two faces every page paints above the fold: the display face used by
    // the navbar wordmark and marketing headlines, and the latin subset of the
    // UI/body face. Both are self-hosted (see theme/styles/fonts.css).
    [
      'link',
      {
        rel: 'preload',
        as: 'font',
        type: 'font/ttf',
        href: '/fonts/OutageCut.ttf',
        crossorigin: '',
      },
    ],
    [
      'link',
      {
        rel: 'preload',
        as: 'font',
        type: 'font/woff2',
        href: '/fonts/space-grotesk-latin.woff2',
        crossorigin: '',
      },
    ],
    // Plausible analytics (self-hosted at annie.forjed.io).
    [
      'script',
      { async: '', src: 'https://annie.forjed.io/js/pa-DCYl0BxgJ-QjKNq6qzmUd.js' },
    ],
    [
      'script',
      {},
      'window.plausible=window.plausible||function(){(plausible.q=plausible.q||[]).push(arguments)},plausible.init=plausible.init||function(i){plausible.o=i||{}};\nplausible.init()',
    ],
    ['meta', { name: 'author', content: 'Forjed' }],
    [
      'meta',
      {
        name: 'keywords',
        content:
          'PHP, local development, Laravel, Herd alternative, Lerd alternative, Herd for Linux, .test domains, HTTPS, macOS, Linux, rootless, open source, PHP versions',
      },
    ],
    // Open Graph + Twitter — the per-page title/description/url are injected by
    // `transformPageData` below; these are the static, page-independent bits.
    ['meta', { property: 'og:type', content: 'website' }],
    ['meta', { property: 'og:site_name', content: 'Yerd' }],
    ['meta', { property: 'og:locale', content: 'en_US' }],
    ['meta', { property: 'og:image', content: OG_IMAGE }],
    ['meta', { property: 'og:image:width', content: '1200' }],
    ['meta', { property: 'og:image:height', content: '630' }],
    [
      'meta',
      {
        property: 'og:image:alt',
        content: 'Yerd - local PHP dev for macOS and Linux',
      },
    ],
    ['meta', { name: 'twitter:card', content: 'summary_large_image' }],
    ['meta', { name: 'twitter:image', content: OG_IMAGE }],
    // Structured data: marks Yerd as a free developer application for rich results.
    [
      'script',
      { type: 'application/ld+json' },
      JSON.stringify({
        '@context': 'https://schema.org',
        '@type': 'SoftwareApplication',
        name: 'Yerd',
        applicationCategory: 'DeveloperApplication',
        operatingSystem: 'macOS, Linux',
        description: SITE_DESCRIPTION,
        url: 'https://yerd.app',
        image: OG_IMAGE,
        license: 'https://opensource.org/licenses/MIT',
        isAccessibleForFree: true,
        offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
      }),
    ],
  ],

  // Per-page SEO: a canonical URL plus page-specific og:/twitter: title and
  // description, so inner pages aren't all tagged with the homepage's metadata.
  // Pages that exist in more than one language also get hreflang alternates and
  // `frontmatter.alternates` (read by the theme); English-only pages get the
  // `y-untranslated` page class, which hides the language menu there.
  transformPageData(pageData, { siteConfig }) {
    const { key, base } = splitLocale(pageData.relativePath)
    const prefix = key === 'root' ? '' : `${key}/`
    const isHome = base === 'index.md'
    const canonical = pageUrl(prefix, base)
    const title = isHome ? pageData.title : `${pageData.title} | Yerd`
    const description =
      pageData.description ||
      siteConfig.userConfig.locales?.[key]?.description ||
      SITE_DESCRIPTION
    const pages = new Set(siteConfig.pages)
    const alternates = LOCALES.filter((l) => pages.has(l.prefix + base))
    pageData.frontmatter.head ??= []
    pageData.frontmatter.head.push(
      ['link', { rel: 'canonical', href: canonical }],
      ['meta', { property: 'og:title', content: title }],
      ['meta', { property: 'og:description', content: description }],
      ['meta', { property: 'og:url', content: canonical }],
      ['meta', { name: 'twitter:title', content: title }],
      ['meta', { name: 'twitter:description', content: description }],
    )
    if (alternates.length >= 2) {
      pageData.frontmatter.head.push(
        ...alternates.map((l) => [
          'link',
          { rel: 'alternate', hreflang: l.hreflang, href: pageUrl(l.prefix, base) },
        ]),
        ['link', { rel: 'alternate', hreflang: 'x-default', href: pageUrl('', base) }],
      )
      pageData.frontmatter.alternates = alternates.map((l) => l.key)
    } else {
      pageData.frontmatter.pageClass = [pageData.frontmatter.pageClass, 'y-untranslated']
        .filter(Boolean)
        .join(' ')
    }
    if (pageData.frontmatter.layout === 'CompareLayout') {
      pageData.frontmatter.head.push(
        ...compareStructuredData(pageData, canonical, key, prefix),
      )
    }
  },

  // VitePress has one global code-copy title, so fr/es/nl/de/zh fences swap it here.
  // This is the render behind both the static HTML and the page's client
  // chunk, so the title survives client-side navigation. withMermaid chains
  // this after its own plugin.
  markdown: {
    config(md) {
      const fence = md.renderer.rules.fence
      if (!fence) return
      md.renderer.rules.fence = (tokens, idx, options, env, self) => {
        const html = fence(tokens, idx, options, env, self)
        const title = COPY_CODE_TITLE[env.localeIndex]
        return title ? html.replace('title="Copy Code"', `title="${title}"`) : html
      }
    },
  },

  // Render node labels as HTML so long text wraps instead of being clipped,
  // and scale diagrams to the container width (good on small screens).
  mermaid: {
    securityLevel: 'loose',
    flowchart: { htmlLabels: true, useMaxWidth: true },
  },

  // Emits llms.txt / llms-full.txt and a clean .md copy of every page
  // (https://llmstxt.org) so agents can consume the docs without HTML noise.
  vite: {
    plugins: [
      llmstxt({
        domain: 'https://yerd.app',
        title: SITE_TITLE,
        description: SITE_DESCRIPTION,
        // The fr/es/nl/de/zh pages would multiply llms-full.txt with duplicate content.
        ignoreFiles: ['fr/**', 'es/**', 'nl/**', 'de/**', 'zh/**'],
      }),
    ],
  },

  themeConfig: {
    logo: '/logo.svg',

    nav: [
      { text: 'Guide', link: '/guide/introduction', activeMatch: '/guide/' },
      { text: 'CLI Reference', link: '/reference/cli/', activeMatch: '/reference/' },
      { text: 'Compare', link: '/vs/', activeMatch: '/vs/' },
      {
        text: 'Developer',
        link: '/developer/architecture',
        activeMatch: '/developer/',
      },
      {
        text: 'v2.1.x',
        items: [
          { text: "What's new in 2.1.3", link: '/releases/v2-1-3' },
          { text: "What's new in 2.1.2", link: '/releases/v2-1-2' },
          { text: "What's new in 2.1.1", link: '/releases/v2-1-1' },
          { text: "What's new in 2.1", link: '/releases/v2-1-0' },
          {
            text: 'Changelog',
            link: 'https://github.com/forjedio/yerd/releases',
          },
          { text: 'Contributing', link: '/developer/contributing' },
        ],
      },
    ],

    sidebar: {
      '/guide/': [
        {
          text: 'Introduction',
          items: [
            { text: 'What is Yerd?', link: '/guide/introduction' },
            { text: 'Getting Started', link: '/guide/getting-started' },
            { text: 'Headless (Servers)', link: '/guide/headless' },
            { text: 'Guides', link: '/guide/guides' },
            { text: 'Switching to Yerd', link: '/guide/switching-to-yerd' },
            { text: 'Importing from Other Tools', link: '/guide/importing-from-other-tools' },
            { text: 'Upgrade Guide', link: '/guide/upgrading-from-v1' },
            { text: 'Features', link: '/guide/desktop-app' },
          ],
        },
        {
          text: 'Using Yerd',
          items: [
            { text: 'Sites', link: '/guide/sites' },
            { text: 'Project File', link: '/guide/project-file' },
            { text: 'Reverse Proxies', link: '/guide/proxies' },
            { text: 'Site Processes', link: '/guide/site-processes' },
            { text: 'Git Worktrees', link: '/guide/worktrees' },
            { text: 'Laravel Rust', link: '/guide/laravel-rust' },
            { text: 'Laravel Go', link: '/guide/laravel-go' },
            { text: 'PHP Versions', link: '/guide/php-versions' },
            { text: 'Code Coverage', link: '/guide/code-coverage' },
            { text: 'Debugging with Xdebug', link: '/guide/xdebug' },
            { text: 'Node.js', link: '/guide/node' },
            { text: 'Tooling', link: '/guide/tooling' },
            { text: 'Services & Databases', link: '/guide/services' },
            { text: 'Mail Capture', link: '/guide/mail' },
            { text: 'Insights', link: '/guide/laravel-dumps' },
            { text: 'AI Agents', link: '/guide/ai-agents' },
            { text: 'Sharing Sites', link: '/guide/sharing' },
            { text: 'HTTPS & Certificates', link: '/guide/https' },
            { text: 'DNS & .test Domains', link: '/guide/dns' },
            { text: 'Elevation & Privileges', link: '/guide/elevation' },
            { text: 'Localhost Access', link: '/guide/localhost-access' },
            { text: 'Outbound Proxy', link: '/guide/corporate-networks' },
            { text: 'The Daemon', link: '/guide/daemon' },
            { text: 'Diagnostics', link: '/guide/diagnostics' },
          ],
        },
      ],

      '/reference/': [
        {
          text: 'CLI Reference',
          items: [
            { text: 'Overview', link: '/reference/cli/' },
            { text: 'Sites', link: '/reference/cli/sites' },
            { text: 'Init', link: '/reference/cli/init' },
            { text: 'Domains', link: '/reference/cli/domains' },
            { text: 'Proxies', link: '/reference/cli/proxies' },
            { text: 'Routing rules', link: '/reference/cli/routes' },
            { text: 'Response headers', link: '/reference/cli/headers' },
            { text: 'Processes', link: '/reference/cli/processes' },
            { text: 'Worktrees', link: '/reference/cli/worktree' },
            { text: 'Laravel Rust', link: '/reference/cli/laravel-rust' },
            { text: 'Laravel Go', link: '/reference/cli/laravel-go' },
            { text: 'HTTPS', link: '/reference/cli/https' },
            { text: 'PHP', link: '/reference/cli/php' },
            { text: 'Exec and Which', link: '/reference/cli/exec' },
            { text: 'Tinker', link: '/reference/cli/tinker' },
            { text: 'Coverage', link: '/reference/cli/coverage' },
            { text: 'Xdebug', link: '/reference/cli/xdebug' },
            { text: 'Tooling', link: '/reference/cli/tooling' },
            { text: 'Services', link: '/reference/cli/services' },
            { text: 'Databases', link: '/reference/cli/db' },
            { text: 'S3 storage', link: '/reference/cli/s3' },
            { text: 'Mail', link: '/reference/cli/mail' },
            { text: 'MCP', link: '/reference/cli/mcp' },
            { text: 'LAN sharing', link: '/reference/cli/lan' },
            { text: 'Network', link: '/reference/cli/network' },
            { text: 'Language', link: '/reference/cli/language' },
            { text: 'Tunnel', link: '/reference/cli/tunnel' },
            { text: 'Diagnostics', link: '/reference/cli/diagnostics' },
            { text: 'Elevation', link: '/reference/cli/elevation' },
            { text: 'Daemon control', link: '/reference/cli/daemon' },
            { text: 'Self-Update', link: '/reference/cli/update' },
            { text: 'Uninstall', link: '/reference/cli/uninstall' },
          ],
        },
        {
          text: 'Configuration',
          items: [
            { text: 'Config file', link: '/reference/configuration' },
            { text: 'Project file (.yerd.toml)', link: '/reference/project-file' },
          ],
        },
      ],

      '/developer/': [
        {
          text: 'Overview',
          items: [
            { text: 'Architecture', link: '/developer/architecture' },
            { text: 'Crates Overview', link: '/developer/crates' },
            { text: 'Building from Source', link: '/developer/building' },
            { text: 'Contributing', link: '/developer/contributing' },
          ],
        },
        {
          text: 'Internals',
          items: [
            { text: 'IPC Protocol', link: '/developer/ipc-protocol' },
            { text: 'Dev-Tool Installers', link: '/developer/dev-tools' },
            { text: 'Cross-Platform Model', link: '/developer/cross-platform' },
            { text: 'Config Schema History', link: '/developer/config-schema-history' },
          ],
        },
        {
          text: 'Crates',
          collapsed: false,
          items: [
            { text: 'yerd-core', link: '/developer/crates/yerd-core' },
            { text: 'yerd-ipc', link: '/developer/crates/yerd-ipc' },
            { text: 'yerd-config', link: '/developer/crates/yerd-config' },
            { text: 'yerd-tls', link: '/developer/crates/yerd-tls' },
            { text: 'yerd-dns', link: '/developer/crates/yerd-dns' },
            { text: 'yerd-proxy', link: '/developer/crates/yerd-proxy' },
            { text: 'yerd-supervise', link: '/developer/crates/yerd-supervise' },
            { text: 'yerd-php', link: '/developer/crates/yerd-php' },
            { text: 'yerd-mail', link: '/developer/crates/yerd-mail' },
            { text: 'yerd-insights', link: '/developer/crates/yerd-insights' },
            { text: 'yerd-mcp', link: '/developer/crates/yerd-mcp' },
            { text: 'yerd-tunnel', link: '/developer/crates/yerd-tunnel' },
            { text: 'yerd-services', link: '/developer/crates/yerd-services' },
            { text: 'yerd-doctor', link: '/developer/crates/yerd-doctor' },
            { text: 'yerd-i18n', link: '/developer/crates/yerd-i18n' },
            { text: 'yerd-platform', link: '/developer/crates/yerd-platform' },
            { text: 'yerd-service-ctl', link: '/developer/crates/yerd-service-ctl' },
            { text: 'yerd-update', link: '/developer/crates/yerd-update' },
            { text: 'yerd-depcheck (test-only)', link: '/developer/crates/yerd-depcheck' },
          ],
        },
        {
          text: 'Binaries',
          collapsed: false,
          items: [
            { text: 'yerdd (daemon)', link: '/developer/binaries/yerdd' },
            { text: 'yerd (CLI)', link: '/developer/binaries/yerd' },
            {
              text: 'yerd-helper (privileged)',
              link: '/developer/binaries/yerd-helper',
            },
            {
              text: 'yerd-forward (macOS ports)',
              link: '/developer/binaries/yerd-forward',
            },
          ],
        },
        {
          text: 'PHP Extension',
          items: [
            { text: 'yerd-php-ext (yerd-dump)', link: '/developer/yerd-php-ext' },
          ],
        },
        {
          text: 'App & Tooling',
          items: [
            { text: 'Desktop App Internals', link: '/developer/gui' },
            { text: 'Build Automation (xtask)', link: '/developer/xtask' },
          ],
        },
      ],
    },

    socialLinks: [
      { icon: 'github', link: 'https://github.com/forjedio/yerd' },
    ],

    editLink: {
      pattern: 'https://github.com/forjedio/yerd/edit/main/docs/:path',
      text: 'Edit this page on GitHub',
    },

    // MiniSearch splits only on spaces and punctuation, and Chinese has neither
    // between words, so runs of Han characters become overlapping bigrams. The
    // function is serialised to the client, so it must not reference anything
    // outside itself.
    search: {
      provider: 'local',
      options: {
        miniSearch: {
          options: {
            tokenize: (text: string) =>
              text.split(/[\n\r\p{Z}\p{P}]+/u).flatMap((word) =>
                word.split(/(\p{Script=Han}+)/u).filter(Boolean).flatMap((part) => {
                  const chars = [...part]
                  if (chars.length < 2 || !/^\p{Script=Han}+$/u.test(part)) return [part]
                  return chars.slice(1).map((char, i) => chars[i] + char)
                }),
              ),
          },
        },
        locales: {
          fr: { translations: frSearch },
          es: { translations: esSearch },
          nl: { translations: nlSearch },
          de: { translations: deSearch },
          zh: { translations: zhSearch },
        },
      },
    },

    footer: {
      message:
        'A <a href="https://forjed.io" target="_blank" rel="noopener">Forjed</a> project. Released under the MIT License.',
      copyright: 'Copyright © 2026 Yerd',
    },
  },
})
