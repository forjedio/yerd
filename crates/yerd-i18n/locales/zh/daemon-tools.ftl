### Daemon (yerdd) tools messages (keys: daemon-*).

daemon-tools-error-download = 下载失败：{ $detail }
daemon-tools-error-integrity = 完整性检查失败：{ $detail }
daemon-tools-error-unpack = 解包失败：{ $detail }
daemon-tools-error-unsupported-host = 此平台上没有可用的 { $tool }
daemon-tools-error-needs-php = 此平台上没有可用的 { $tool }（需要先安装 PHP）
daemon-tools-error-needs-composer = 此平台上没有可用的 { $tool }（需要先安装 Composer）
daemon-tools-error-unknown = 未知的工具 { $id }

daemon-tools-installing = 正在安装 { $tool }…
daemon-tools-installed = 已安装 { $tool }
daemon-tools-install-error = 错误：{ $error }
daemon-tools-fetching-release = 正在获取 { $tool } 的发布信息…
daemon-tools-downloading = 正在下载 { $asset }…
daemon-tools-installed-version = 已安装 { $tool } { $version }
daemon-tools-extracting = 正在解压…

daemon-tools-node-resolving = 正在解析 Node 版本 { $selector }
daemon-tools-node-downloading = 正在下载 { $asset }
daemon-tools-node-verifying = 正在验证 SHA-256 校验值
daemon-tools-node-unpacking = 正在解包

daemon-tools-rustup-no-home = 无法确定你的用户主目录
daemon-tools-rustup-updating = 正在通过 { $rustup } 更新 Rust 稳定版工具链…
daemon-tools-rustup-init-missing = rustup-init 已运行完毕，缺少 { $path }
daemon-tools-rustup-downloading-init = 正在下载 rustup-init…
daemon-tools-rustup-verifying = 正在验证…
daemon-tools-rustup-running-init = 正在运行 rustup-init（stable 工具链，default 配置）…

daemon-tools-go-missing = 尚未安装 Go。Laravel Go 需要 Go { $min } 或更新版本，请运行 `yerd install tool go`，或在 Yerd 的“开发工具”中点击 Go 卡片上的“安装”。
daemon-tools-go-path-unknown = Yerd 无法读取登录 Shell 的 PATH，无法确定站点将使用哪个 Go。Laravel Go 需要 { $min } 或更新版本，通过 `yerd install tool go` 安装的版本会优先使用。
daemon-tools-go-version-unknown = Yerd 无法读取 { $path } 处的 Go 版本。Laravel Go 需要 { $min } 或更新版本。若站点无法启动，请运行 `yerd install tool go`。
daemon-tools-go-managed-too-old = Yerd 的 Go { $version } 低于 Laravel Go 要求的版本 { $min }。请运行 `yerd install tool go` 更新，也可在 Yerd 的“开发工具”中等待出现可用版本后，点击 Go 项的“更新”。
daemon-tools-go-external-too-old = 已在 { $path } 安装 Go { $version }，需要 { $min } 或更新版本。请运行 `yerd install tool go`，或在 Yerd 的“开发工具”中点击 Go 卡片上的“安装 Go”。Yerd 管理的 Go 会在 PATH 中优先使用。
daemon-tools-go-create-fix = 在“新建站点”或“开发工具”中点击“安装 Go”，也可运行 `yerd install tool go`。
daemon-tools-go-create-missing = 尚未安装 Go。Laravel Go 需要 Go { $min } 或更新版本。请在“新建站点”中或“开发工具”的 Go 卡片上点击“安装 Go”，也可运行 `yerd install tool go`。
daemon-tools-go-create-path-unknown = Yerd 无法读取登录 Shell 的 PATH 来查找 Go。Laravel Go 需要 { $min } 或更新版本。请{ $fix }
daemon-tools-go-create-version-unknown = Yerd 无法读取 { $path } 处的 Go 版本。Laravel Go 需要 { $min } 或更新版本。请{ $fix }
daemon-tools-go-create-managed-too-old = 已安装 Go { $version }，需要 { $min } 或更新版本。请在“新建站点”中点击“更新 Go”，在 Yerd 的“开发工具”中更新 Go，或运行 `yerd install tool go`。
daemon-tools-go-create-external-too-old = 已在 { $path } 安装 Go { $version }，需要 { $min } 或更新版本。请在“新建站点”或“开发工具”中点击“安装 Go”（Yerd 管理的 Go 会在 PATH 中优先使用），或运行 `yerd install tool go`。

daemon-tools-laravel-cli-version-mismatch = 下载的 Laravel CLI 报告版本为 { $reported }，预期版本为 { $version }
daemon-tools-laravel-cli-install-failed = 无法安装 Laravel CLI：{ $error }
daemon-tools-laravel-cli-go-fix = 在“新建站点”中点击“更新 Laravel CLI”，或运行 `yerd install tool laravel-cli`。也可在 Yerd 的“开发工具”中等待出现可用版本后，点击 Laravel CLI 项的“更新”。
daemon-tools-laravel-cli-too-old = 已安装 Laravel CLI { $version }。Laravel Go 需要 { $min } 或更新版本。请{ $fix }
daemon-tools-laravel-cli-version-unknown = Yerd 无法读取 Laravel CLI 的版本。Laravel Go 需要 { $min } 或更新版本。请{ $fix }

daemon-adminer-not-installed = 尚未安装 Adminer。请运行 `yerd install tool adminer`，或在 Yerd 的“开发工具”中点击 Adminer 卡片上的“安装”。
daemon-adminer-unsupported = Adminer 无法打开此数据库引擎。请改用其自带客户端，例如 `clickhouse-client`。
daemon-adminer-not-routed = Adminer 已安装，但 Yerd 无法写入提供服务所需的文件（详情请查看守护进程日志）。请运行 `yerd install tool adminer` 重新安装。
daemon-adminer-files-failed = Adminer 已下载，但 Yerd 无法写入提供服务所需的文件（详情请查看守护进程日志），因此暂未提供服务。请运行 `yerd install tool adminer` 重试。
daemon-adminer-domain-in-use = { $domain } 已被 { $owner } 使用，因此 Adminer 不在该域名上提供服务。请运行 `yerd adminer domain <domain>`，或在 Yerd 的“开发工具”中的 Adminer 项上为其更换域名。
daemon-adminer-php-missing = Adminer 使用默认 PHP 版本（{ $php }）运行，但该版本尚未安装。请运行 `yerd install php { $php }` 安装。
daemon-adminer-invalid-database = 数据库名称 { $name } 无效：{ $detail }
daemon-adminer-unreachable = Yerd 的 Web 代理未运行，或 .{ $tld } 域名无法解析，因此无法打开 Adminer。请运行 `yerd doctor` 查看原因。
daemon-web-tool-invalid-domain = { $domain } 不能用作 Web 工具的域名：{ $detail }
daemon-web-tool-wildcard-domain = Web 工具的域名不能是通配符域名
daemon-web-tool-domain-claimed = { $domain } 已被 { $owner } 使用。请选择未被任何站点或代理使用的域名。
