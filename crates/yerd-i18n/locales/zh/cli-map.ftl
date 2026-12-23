### yerd CLI response rendering in map.rs (keys: cli-map-*).

## Usage errors

cli-map-php-legacy-not-default = PHP { $version } 是已停止支持的旧版本，无法通过 `yerd use` 设为全局默认版本。仍可用于单个站点（`yerd use <site> { $version }`），也可直接运行 `php{ $version }`。
cli-map-use-default-needs-site = `--default` 用于取消单个站点固定的 PHP 版本：`yerd use <site> --default`。如需将 PHP { $version } 设为全局默认版本，请运行 `yerd use { $version }`。
cli-map-php-legacy-needs-flag = PHP { $version } 是已停止支持的旧版本，可能包含尚未修复的安全漏洞，缺少代码覆盖率（phpcover）和 yerd-dumps 支持，也无法设为默认版本。如需安装，请加上 `--legacy` 重新运行：`yerd install php { $version } --legacy`。
cli-map-tool-version-node-only = 目前只有 Node 支持指定工具版本。
cli-map-node-exact-version = 需要已安装的完整 Node 版本号，例如 22.12.0，实际收到 { $version }。
cli-map-update-php-no-flags = --yes/--edge/--stable/--force 仅适用于无子命令的 `yerd update`。运行 `yerd update php` 时请省略这些参数。
cli-map-service-no-overrides = { $service } 不支持配置覆盖项。
cli-map-managed-by-yerd = { $key } 由 Yerd 管理：{ $hint }
cli-map-proxy-edit-missing-url = 规则 { $site }{ $prefix } 缺少上游 URL。用法：yerd proxy edit <site> <prefix> <url>
cli-map-invalid-prefix = 路径前缀 { $prefix } 无效，须以 '/' 开头。
cli-map-invalid-domain = 域名 { $domain } 无效：{ $reason }
cli-map-domain-empty = 不能为空
cli-map-domain-needs-tld = 须为包含顶级域名的完整域名
cli-map-domain-empty-label = 包含空标签
cli-map-domain-wildcard-leftmost = '*' 只能作为最左侧的标签
cli-map-domain-bad-chars = 标签只能包含 [a-z0-9-] 范围内的字符，最左侧可用 '*' 作为通配标签。
cli-map-token-required = 需要令牌
cli-map-no-token-action = 此隧道操作无需令牌。
cli-map-invalid-php-version = PHP 版本 { $input } 无效：{ $error }
cli-map-ext-path-utf8 = 扩展路径须采用有效的 UTF-8 编码。
cli-map-unknown-php-setting = 未知的 PHP 设置 { $setting }。支持的设置：{ $supported }
cli-map-invalid-site-name = 站点名称 { $name } 无效：{ $error }
cli-map-invalid-target-name = 站点或代理名称 { $name } 无效：{ $error }

## Tunnels and secrets

cli-map-cleanup-unknown = Cloudflare 快捷链接可能已启动，并仍可公开访问。请运行 `yerd tunnel status` 检查，再用 `yerd tunnel stop <site> --provider cloudflare` 停止。
cli-map-unsupported-provider = 运行中的 Yerd 守护进程暂不支持通过 { $provider } 共享。请重启 Yerd 后重试。
cli-map-cleanup-failed = { $site } 可能仍可通过 Cloudflare 快捷链接公开访问。请运行 `yerd tunnel stop { $site } --provider cloudflare` 停止。
cli-map-prompt-ngrok-token = 请粘贴 ngrok authtoken：{ " " }
cli-map-prompt-zrok-token = 请粘贴 zrok 账号令牌：{ " " }

## Service notes

cli-map-meilisearch-note = 切换 Meilisearch 版本时，请使用 Laravel Scout 重建索引（scout:sync-index-settings 和 scout:import）。旧版本的数据会保留，直到执行 uninstall --purge。
cli-map-release-line-note = { $name } { $new } 使用独立的数据目录，首次运行 { $new } 时该目录为空。{ $old } 的数据保留在 data-{ $old }，切回 { $old } 后即可继续使用。
cli-map-service-updated = 已将 { $service } 更新到其发行系列的最新补丁版本

## Shared words

cli-map-unknown = 未知
cli-map-yes = 是
cli-map-no = 否
cli-map-not-installed = 未安装
cli-map-default-tag = （默认）
cli-map-default-suffix = { $value }（默认）
cli-map-installed-suffix = { $value }（已安装）
cli-map-primary-suffix = { $domain }（主域名）
cli-map-apex-shadowed-by = 根域名被 { $by } 覆盖
cli-map-managed-by = （由 { $service } 管理）
cli-map-state-running = 运行中
cli-map-state-stopped = 已停止
cli-map-state-failed = 失败

## Table column headings

cli-map-col-name = 名称
cli-map-col-kind = 类型
cli-map-col-php = PHP
cli-map-col-secure = HTTPS
cli-map-col-served = 已提供服务
cli-map-col-docroot = 文档根目录
cli-map-col-front-ctrl = 前端控制器
cli-map-col-domain = 域名
cli-map-col-wordpress = WordPress
cli-map-col-id = ID
cli-map-col-from = 发件人
cli-map-col-subject = 主题
cli-map-col-service = 服务
cli-map-col-state = 运行状态
cli-map-col-port = 端口
cli-map-col-version = 版本
cli-map-col-enabled = 已启用
cli-map-col-installed = 已安装
cli-map-col-update = 更新
cli-map-col-available = 可安装
cli-map-col-tool = 工具
cli-map-col-status = 状态
cli-map-col-commands = 命令
cli-map-col-location = 位置
cli-map-col-site = 站点
cli-map-col-provider = 提供商
cli-map-col-url = URL
cli-map-col-binary = 二进制文件
cli-map-col-settings = 设置
cli-map-col-exposed-site = 已公开的站点
cli-map-col-hostname = 主机名
cli-map-col-created = 创建时间
cli-map-col-size = 大小

## Network

cli-map-network-mode = 模式：{ $mode }
cli-map-network-manual = 手动：http { $http } / https { $https }
cli-map-network-same-as-http = 与 http 相同
cli-map-network-in-use = 当前使用：http { $http } / https { $https }（来自 { $source }）
cli-map-network-direct = 直连
cli-map-network-bypass = 绕过代理：{ $list }
cli-map-network-in-use-direct = 当前使用：直连（无代理）
cli-map-network-your-bypass = 你的绕过代理条目：{ $list }
cli-map-network-via = 通过 { $via }（{ $source }）
cli-map-network-request-failed = 请求失败

## Sites and domains

cli-map-domains-no-site = 没有名为 { $name } 的站点。可运行 `yerd proxy list` 查看代理的域名。
cli-map-domains-none = 暂无站点。
cli-map-sites-none = 暂无站点
cli-map-site-parked = 托管
cli-map-site-linked = 关联
cli-map-site-direct = 直连
cli-map-parked-none = 暂无托管目录

## Self-update

cli-map-update-current = 当前版本：
cli-map-update-latest-stable = 最新稳定版：
cli-map-update-latest-edge = 最新尝鲜版：
cli-map-update-channel = 更新渠道：
cli-map-update-status = 状态：
cli-map-update-source = 来源：
cli-map-update-available = 可更新至 { $version }
cli-map-update-up-to-date-prerelease = 已是最新版本（当前预发布版领先于稳定版）
cli-map-update-up-to-date = 已是最新版本
cli-map-update-source-cached = 缓存（离线，显示上次获取的信息）
cli-map-update-source-live = 实时
cli-map-update-source-unverified = 缓存（更新清单未通过签名校验，显示上次获取的信息）

## Node

cli-map-node-none = 尚未安装 Node。
cli-map-node-installed = 已安装的 Node 版本：

## Generic replies

cli-map-no-log-output = 暂无日志输出
cli-map-no-overrides = 暂无配置覆盖项
cli-map-no-databases = 暂无数据库
cli-map-no-snapshots = 暂无快照
cli-map-snapshot-keep = 每个数据库保留最新的 { $count } 个未命名快照。已命名的快照始终保留。
cli-map-db-job-snapshot = 快照
cli-map-db-job-restore = 恢复
cli-map-db-job-import = 导入
cli-map-no-buckets = 暂无存储桶
cli-map-bucket-stats = { $objects } 个对象，{ $size }（{ $bytes } 字节）
cli-map-bucket-dropped = 已删除存储桶并移除 { $objects } 个对象
cli-map-s3-endpoint = 端点：{ $endpoint }
cli-map-s3-access-key = 访问密钥 ID：{ $key }
cli-map-s3-secret-key = 私密访问密钥：{ $key }
cli-map-s3-secret-hidden = （已隐藏，传入 --show-secret 可查看）
cli-map-unexpected-response = 收到守护进程的意外响应。

## PHP and Xdebug

cli-map-php-none-installed = 尚未安装 PHP（默认版本：{ $default }）。请运行 `yerd install php { $default }`。
cli-map-xdebug-on-modes = 已开启   模式：{ $modes }  启动时机：{ $start }
cli-map-xdebug-on-not-loaded = 已开启（此平台暂不提供，尚未加载）
cli-map-xdebug-off = 已关闭
cli-map-xdebug-not-available = 不可用
cli-map-xdebug-ide-port = IDE 默认应监听 { $port } 端口。如已修改 `xdebug.client_port`，请让 IDE 使用相同的端口。
cli-map-php-update-available = 有可用更新：{ $installed } → { $latest }
cli-map-php-settings = 设置：
cli-map-php-overrides = （覆盖 { $value }）
cli-map-php-overrides-default = （覆盖默认值 { $default }）
cli-map-php-default = PHP 默认值
cli-map-php-global = 全局 { $value }
cli-map-php-none-available = 未找到适用于此平台的可安装 PHP 版本。
cli-map-php-legacy-heading = 旧版（已停止支持，缺少代码覆盖率和调试输出，无法设为默认）：
cli-map-php-ext-none = 尚未注册自定义 PHP 扩展。
cli-map-php-ext-missing = （缺失！）

## Proxies, headers and routes

cli-map-proxies-none = 尚未配置代理。
cli-map-proxies-whole-host = 整站代理：
cli-map-proxies-domains = 域名：{ $list }
cli-map-proxies-path-rules = 路径规则：
cli-map-headers-none-for = 尚未为 { $site } 配置响应头。
cli-map-headers-none = 尚未配置响应头。
cli-map-headers-title = 响应头：
cli-map-routes-none-for = 尚未为 { $site } 配置路由规则。
cli-map-routes-none = 尚未配置路由规则。
cli-map-routes-title = 路由规则：

## Laravel Rust and Go

cli-map-laravel-rust-app-on = { $site }：Laravel Rust 应用运行于 127.0.0.1:{ $port }
cli-map-laravel-go-app-on = { $site }：Laravel Go 应用运行于 127.0.0.1:{ $port }
cli-map-laravel-go-problem = Go 配置需要处理：{ $problem }
cli-map-app-managed = Yerd 会在首次请求时运行 `npm run dev`（进程 { $process }）。若缺少 node_modules，会先执行一次 `npm install`。也可以自行运行：{ $command }
cli-map-app-unmanaged-start = 请在站点目录中手动启动应用：
cli-map-app-unmanaged-let = 或让 Yerd 运行：{ $command }
cli-map-laravel-rust-trust-proxies = src/app.rs 缺少 trust_proxies 调用，因此应用不会信任 Yerd 设置的 X-Forwarded-* 请求头（HTTPS 和主机名）。请添加：
cli-map-laravel-go-trust-proxies = bootstrap/app.go 未设置 m.Proxies，导致应用忽略 Yerd 的 X-Forwarded-* 请求头，并在 HTTPS 下生成 http:// URL。请在 Middleware 函数内添加：

## Remote setup

cli-map-remote-setup-intro = 请在另一台设备上运行以下命令（需要 sudo、curl 和 openssl）：
cli-map-remote-setup-how =
    此命令通过 HTTP 下载 Yerd 的独立安装脚本，
    验证它的 SHA-256 是否与本屏显示的值一致（该值用于建立信任），再运行脚本。
    脚本会安装内置 CA（写入系统信任存储，Linux 下还包括 Firefox/Chromium/Brave），
    并将 Yerd 站点域名指向本机。如果哈希值不一致，'&&' 命令链会在运行 sudo 之前中止。
    此代码在 { $minutes } 分钟后失效，且只能使用一次。
    哈希校验是安全保证，务必执行。以后可在该设备上运行以下命令撤销：
    sudo bash yerd-setup.sh uninstall

## Mail

cli-map-mails-none = 暂无捕获的邮件
cli-map-mail-no-subject = （无主题）
cli-map-mail-from = 发件人：
cli-map-mail-to = 收件人：
cli-map-mail-subject = 主题：
cli-map-mail-html-only = （仅含 HTML 的邮件，请在桌面应用中打开）
cli-map-mail-empty = （空邮件）

## Services and tools

cli-map-services-none = 暂无服务
cli-map-services-none-available = 暂无可用服务
cli-map-tools-none = 暂无开发工具
cli-map-tool-installed = 已安装
cli-map-tool-external = 外部安装
cli-map-tool-external-version = 外部安装 { $version }
cli-map-tool-found = 已找到
cli-map-tool-found-version = 已找到 { $version }
cli-map-tool-not-installed-found-needs = 未安装（{ $found }，需要 { $min }+）
cli-map-tool-not-installed-found = 未安装（{ $found }）

## Tunnels

cli-map-tunnels-cloudflared-missing = 未安装（请运行 `yerd install tool cloudflared`）
cli-map-tunnels-none = 暂无活动隧道
cli-map-tunnel-password = （密码）
cli-map-tunnel-static-domain = （固定域名）
cli-map-tunnel-online = 在线
cli-map-tunnel-retrying = 连接失败，正在重试
cli-map-tunnel-connecting = 正在连接
cli-map-tunnel-reconnecting = 正在重新连接
cli-map-provider-ready = 已就绪
cli-map-provider-needs-setup = 需要配置
cli-map-provider-update = 请在“开发工具”中更新至 { $version }
cli-map-provider-account-connected = 账号已连接
cli-map-provider-no-account = 未连接账号
cli-map-provider-no-token = 无令牌
cli-map-provider-token = 令牌 { $hint }
cli-map-provider-token-domain = { $token }，域名 { $domain }
cli-map-provider-enabled = 已启用
cli-map-provider-not-enabled = 未启用
cli-map-provider-default = 新建共享默认使用：{ $provider }
cli-map-named-tunnels-none = 暂无命名隧道
cli-map-named-tunnels-zone = 授权域名：{ $zone }

## Status

cli-map-status-label-daemon = 守护进程
cli-map-status-label-version = 版本
cli-map-status-label-tld = 顶级域名
cli-map-status-label-http = http
cli-map-status-label-https = https
cli-map-status-label-ports = 端口
cli-map-status-label-dns = DNS
cli-map-status-label-ca = CA
cli-map-status-label-resolver = 解析器
cli-map-status-label-load = 负载
cli-map-status-label-sites = 站点
cli-map-status-label-php = PHP
cli-map-status-daemon-running = 运行中（PID { $pid }，已运行 { $uptime }{ $rss }）
cli-map-status-http-unbound = 未提供服务，无法绑定 { $port }（请运行 `yerd doctor`）
cli-map-status-https-unbound = 未提供服务，无法绑定 { $port }
cli-map-status-ports-conflict = 端口冲突，其他进程占用了 80/443（请运行 `yerd doctor`）
cli-map-status-stale-redirect = 重定向已失效，转发器指向未监听的端口（请运行 `sudo yerd elevate ports`。若已启用局域网模式，再运行 `sudo yerd elevate lan`。详见 `yerd doctor`）
cli-map-status-stale-lan-redirect = 局域网重定向已失效，其他设备会访问未监听的端口（请运行 `sudo yerd elevate lan`。详见 `yerd doctor`）
cli-map-status-dns-unbound = 未提供域名解析，无法绑定端口 { $port }（请运行 `yerd doctor`）
cli-map-status-ca-trusted = 受信任：{ $trusted }  （{ $path }）
cli-map-status-resolver-installed = 已安装：{ $installed }
cli-map-status-resolver-hint = 未安装解析器。请通过 http://localhost{ $port }/~<name>.{ $tld } 访问站点。
cli-map-status-sites = { $parked } 个托管站点，{ $linked } 个关联站点，{ $secured } 个已启用 HTTPS 的站点
cli-map-status-php-none = 均未安装
cli-map-port-redirected = 已重定向
cli-map-port-fallback = 备用

## Doctor

cli-map-doctor-no-findings = 未发现问题
cli-map-doctor-no-fixes = 没有可用的自动修复
cli-map-doctor-applied-fixes = 已应用的修复：
cli-map-doctor-needs-attention = 仍需处理：
