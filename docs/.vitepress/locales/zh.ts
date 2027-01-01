import type { DefaultTheme, UserConfig } from 'vitepress'

type Locale = NonNullable<UserConfig<DefaultTheme.Config>['locales']>[string]

// Simplified Chinese locale: translated nav, sidebars and default-theme labels for /zh/.
// Developer docs stay English, so their links are unprefixed.
export const zh: Locale = {
  label: '简体中文',
  lang: 'zh-Hans',
  description:
    '一款快速、无需 root、开源的 macOS 和 Linux 本地 PHP 开发环境。通过 HTTP 和 HTTPS 提供 .test 站点，每个站点使用不同的 PHP 版本，并通过一个小巧的守护进程管理数据库、邮件和开发工具。Laravel Herd 的替代方案。',

  themeConfig: {
    nav: [
      { text: '指南', link: '/zh/guide/introduction', activeMatch: '/zh/guide/' },
      { text: 'CLI 参考', link: '/zh/reference/cli/', activeMatch: '/zh/reference/' },
      { text: '对比', link: '/zh/vs/', activeMatch: '/zh/vs/' },
      {
        text: '开发者',
        link: '/developer/architecture',
        activeMatch: '/developer/',
      },
      {
        text: 'v2.1.x',
        items: [
          { text: '2.1.3 新功能', link: '/zh/releases/v2-1-3' },
          { text: '2.1.2 新功能', link: '/zh/releases/v2-1-2' },
          { text: '2.1.1 新功能', link: '/zh/releases/v2-1-1' },
          { text: '2.1 新功能', link: '/zh/releases/v2-1-0' },
          {
            text: '更新日志',
            link: 'https://github.com/forjedio/yerd/releases',
          },
          { text: '参与贡献', link: '/developer/contributing' },
        ],
      },
    ],

    sidebar: {
      '/zh/guide/': [
        {
          text: '简介',
          items: [
            { text: 'Yerd 是什么？', link: '/zh/guide/introduction' },
            { text: '快速上手', link: '/zh/guide/getting-started' },
            { text: '无界面模式（服务器）', link: '/zh/guide/headless' },
            { text: '操作指南', link: '/zh/guide/guides' },
            { text: '切换到 Yerd', link: '/zh/guide/switching-to-yerd' },
            { text: '从其他工具导入', link: '/zh/guide/importing-from-other-tools' },
            { text: '升级指南', link: '/zh/guide/upgrading-from-v1' },
            { text: '功能', link: '/zh/guide/desktop-app' },
          ],
        },
        {
          text: '使用 Yerd',
          items: [
            { text: '站点', link: '/zh/guide/sites' },
            { text: '项目文件', link: '/zh/guide/project-file' },
            { text: '反向代理', link: '/zh/guide/proxies' },
            { text: '站点进程', link: '/zh/guide/site-processes' },
            { text: 'Git 工作树', link: '/zh/guide/worktrees' },
            { text: 'Laravel Rust', link: '/zh/guide/laravel-rust' },
            { text: 'Laravel Go', link: '/zh/guide/laravel-go' },
            { text: 'PHP 版本', link: '/zh/guide/php-versions' },
            { text: '代码覆盖率', link: '/zh/guide/code-coverage' },
            { text: '使用 Xdebug 调试', link: '/zh/guide/xdebug' },
            { text: 'Node.js', link: '/zh/guide/node' },
            { text: '开发工具', link: '/zh/guide/tooling' },
            { text: '服务与数据库', link: '/zh/guide/services' },
            { text: '邮件捕获', link: '/zh/guide/mail' },
            { text: 'Insights', link: '/zh/guide/laravel-dumps' },
            { text: 'AI 智能体', link: '/zh/guide/ai-agents' },
            { text: '共享站点', link: '/zh/guide/sharing' },
            { text: 'HTTPS 与证书', link: '/zh/guide/https' },
            { text: 'DNS 与 .test 域名', link: '/zh/guide/dns' },
            { text: '提权与权限', link: '/zh/guide/elevation' },
            { text: '本地主机访问', link: '/zh/guide/localhost-access' },
            { text: '出站代理', link: '/zh/guide/corporate-networks' },
            { text: '守护进程', link: '/zh/guide/daemon' },
            { text: '诊断', link: '/zh/guide/diagnostics' },
          ],
        },
      ],

      '/zh/reference/': [
        {
          text: 'CLI 参考',
          items: [
            { text: '概览', link: '/zh/reference/cli/' },
            { text: '站点', link: '/zh/reference/cli/sites' },
            { text: 'Init', link: '/zh/reference/cli/init' },
            { text: '域名', link: '/zh/reference/cli/domains' },
            { text: '代理', link: '/zh/reference/cli/proxies' },
            { text: '路由规则', link: '/zh/reference/cli/routes' },
            { text: '响应头', link: '/zh/reference/cli/headers' },
            { text: '进程', link: '/zh/reference/cli/processes' },
            { text: '工作树', link: '/zh/reference/cli/worktree' },
            { text: 'Laravel Rust', link: '/zh/reference/cli/laravel-rust' },
            { text: 'Laravel Go', link: '/zh/reference/cli/laravel-go' },
            { text: 'HTTPS', link: '/zh/reference/cli/https' },
            { text: 'PHP', link: '/zh/reference/cli/php' },
            { text: 'Exec 与 Which', link: '/zh/reference/cli/exec' },
            { text: 'Tinker', link: '/zh/reference/cli/tinker' },
            { text: '代码覆盖率', link: '/zh/reference/cli/coverage' },
            { text: 'Xdebug', link: '/zh/reference/cli/xdebug' },
            { text: '开发工具', link: '/zh/reference/cli/tooling' },
            { text: '服务', link: '/zh/reference/cli/services' },
            { text: '数据库', link: '/zh/reference/cli/db' },
            { text: 'S3 存储', link: '/zh/reference/cli/s3' },
            { text: '邮件', link: '/zh/reference/cli/mail' },
            { text: 'MCP', link: '/zh/reference/cli/mcp' },
            { text: '局域网共享', link: '/zh/reference/cli/lan' },
            { text: '网络', link: '/zh/reference/cli/network' },
            { text: '语言', link: '/zh/reference/cli/language' },
            { text: '隧道', link: '/zh/reference/cli/tunnel' },
            { text: '诊断', link: '/zh/reference/cli/diagnostics' },
            { text: '提权', link: '/zh/reference/cli/elevation' },
            { text: '守护进程控制', link: '/zh/reference/cli/daemon' },
            { text: '自我更新', link: '/zh/reference/cli/update' },
            { text: '卸载', link: '/zh/reference/cli/uninstall' },
          ],
        },
        {
          text: '配置',
          items: [
            { text: '配置文件', link: '/zh/reference/configuration' },
            { text: '项目文件（.yerd.toml）', link: '/zh/reference/project-file' },
          ],
        },
      ],
    },

    outline: { label: '本页内容' },
    docFooter: { prev: '上一页', next: '下一页' },
    lastUpdated: {
      text: '最后更新于',
      formatOptions: { dateStyle: 'short', timeStyle: 'short', forceLocale: true },
    },
    editLink: {
      pattern: 'https://github.com/forjedio/yerd/edit/main/docs/:path',
      text: '在 GitHub 上编辑此页',
    },
    footer: {
      message:
        '<a href="https://forjed.io" target="_blank" rel="noopener">Forjed</a> 旗下项目，基于 MIT 许可证发布。',
      copyright: 'Copyright © 2026 Yerd',
    },
    returnToTopLabel: '回到顶部',
    sidebarMenuLabel: '菜单',
    darkModeSwitchLabel: '外观',
    lightModeSwitchTitle: '切换到浅色模式',
    darkModeSwitchTitle: '切换到深色模式',
    langMenuLabel: '切换语言',
    skipToContentLabel: '跳到正文',
    notFound: {
      title: '页面未找到',
      quote: '但如果你不改变方向，并且继续寻找，也许终会抵达你要去的地方。',
      linkLabel: '前往首页',
      linkText: '返回首页',
    },
  },
}

// Simplified Chinese labels for the local search box and modal.
export const zhSearch: DefaultTheme.LocalSearchOptions['translations'] = {
  button: {
    buttonText: '搜索',
    buttonAriaLabel: '搜索',
  },
  modal: {
    displayDetails: '显示详细列表',
    resetButtonTitle: '清除查询',
    backButtonTitle: '关闭搜索',
    noResultsText: '没有结果：',
    footer: {
      selectText: '选择',
      selectKeyAriaLabel: '回车',
      navigateText: '导航',
      navigateUpKeyAriaLabel: '上箭头',
      navigateDownKeyAriaLabel: '下箭头',
      closeText: '关闭',
      closeKeyAriaLabel: 'Esc',
    },
  },
}
