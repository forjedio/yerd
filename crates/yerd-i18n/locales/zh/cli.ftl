### yerd CLI output (keys: cli-*).

cli-language-current = 当前语言：{ $name }（{ $code }）
cli-language-set = 已将语言设为{ $name }（{ $code }）。

cli-prompt-hint-default-yes = 是/否，默认是
cli-prompt-hint-default-no = 是/否，默认否

## Client errors (error.rs)

cli-error-daemon-not-running = 守护进程未运行，请启动 `yerdd`（{ $cause }）
cli-error-ipc = IPC：{ $cause }
cli-error-platform = 平台：{ $cause }
cli-error-fingerprint = CA 指纹无效：应为 64 个小写十六进制字符

## Top-level dispatch (lib.rs, main.rs)

cli-main-runtime-failed = 无法创建 Tokio 运行时：{ $cause }
cli-lib-unix-only = { $command } 仅适用于 macOS 和 Linux
cli-lib-service-saved = 已保存，请重启服务使设置生效：yerd service restart { $service }
cli-lib-update-channel-preview = 当前预览 { $channel } 更新渠道，已保存的偏好保持不变。添加 --yes 即可切换
cli-lib-unexpected-response = 收到意外响应：{ $response }
cli-lib-unexpected-status-response = Status 请求收到意外响应：{ $response }
cli-lib-unexpected-daemon-response = 守护进程返回了意外响应
cli-lib-restart-timeout = 等待守护进程重启超时
cli-lib-lan-enable-restart-unconfirmed = 已保存启用局域网访问的设置，无法确认守护进程是否已重启：{ $cause }
cli-lib-lan-disable-restart-unconfirmed = 已保存关闭局域网访问的设置，无法确认守护进程是否已重启：{ $cause }
cli-lib-lan-restart-manually = 请手动重启守护进程使更改生效。
cli-lib-lan-enabled = 已启用局域网访问并重启守护进程。
cli-lib-lan-next-macos = 接下来，请安装局域网端口重定向（只需一次，需要 root 权限）：
cli-lib-lan-next-macos-ports = （此操作还需要 `sudo yerd elevate ports`，请确保已先运行该命令。）
cli-lib-lan-next-linux = 请确保已运行 `sudo yerd elevate ports` 以绑定 80/443 端口，并在主机防火墙中向局域网开放 80/443/1053 端口（参见 `yerd lan status`）。
cli-lib-lan-provision = 然后使用以下命令配置设备：  yerd remote-setup
cli-lib-lan-check = 可随时运行以下命令查看局域网访问状态：  yerd lan status
cli-lib-lan-disabled = 已关闭局域网访问并重启守护进程（现已恢复为仅监听回环地址）。
cli-lib-lan-forwarder-remove = macOS 局域网端口转发器需要单独提权管理，请用以下命令移除：
cli-lib-lan-forwarder-residual = 移除前，`yerd lan status` 会将其标记为残留项。
cli-lib-lan-status-off = 局域网访问：已关闭（仅通过回环地址提供站点服务）。
cli-lib-lan-status-enable-hint = 运行以下命令启用：  yerd lan enable
cli-lib-lan-status-residual-note = 提示：若之前运行过 `sudo yerd elevate lan`，请用 `sudo yerd unelevate lan` 移除残留的局域网转发器。
cli-lib-lan-status-on = 局域网访问：已开启（已配置）。
cli-lib-lan-status-address = {"  "}局域网地址：    { $ip }
cli-lib-lan-status-address-unknown = {"  "}局域网地址：    <发现失败，解析结果将回退到回环地址>
cli-lib-lan-status-bootstrap-listening = {"  "}初始化服务：    正在监听（运行 `yerd remote-setup` 配置设备）
cli-lib-lan-status-bootstrap-unbound = {"  "}初始化服务：    未绑定（端口可能已被占用，请检查 `lan_setup_port`）
cli-lib-lan-status-macos-redirect = {"  "}macOS 重定向：  若仍无法从局域网访问 80/443 端口，请运行 `sudo yerd elevate lan` 和 `elevate ports`。
cli-lib-lan-status-linux-firewall = {"  "}Linux：         请确保已运行 `sudo yerd elevate ports`，且主机防火墙允许局域网访问 TCP 80/443 端口、1053 端口（UDP 和 TCP）、远程配置端口（`lan_setup_port`，默认 TCP 7073）以及已开放站点的端口（TCP 7400-7599）。

## Sites open on the LAN (lan_cmd.rs)

cli-lan-open-url = { $site } 已在局域网中开放：{ $url }
cli-lan-open-scan = 使用同一网络中的手机扫描：
cli-lan-open-inactive = { $site } 的局域网端口为 { $port }，但尚未提供服务：局域网模式已关闭，或未找到本机的局域网地址。运行 `yerd lan status` 查看具体原因。
cli-lan-open-unbound = { $site } 的局域网端口为 { $port }，但无法绑定该端口。请释放端口后重新运行 `yerd lan open { $site }`。
cli-lan-closed = 已停止在局域网中提供 { $site }。
cli-lan-status-sites = {"  "}已开放站点：
cli-lan-status-sites-none = {"  "}已开放站点：    无（可用 `yerd lan open <site>` 开放站点）
cli-lan-status-site-idle = {"    "}{ $site }  端口 { $port }（当前未提供服务）
cli-lan-warning-env-url = 警告：.env 中的 { $key } 指向 .{ $tld } 主机，因此基于它生成的链接或资源无法在该设备上加载。
cli-lan-warning-vite = 提示：此站点使用 Vite，其开发服务器只在本机运行，因此实时重载无法到达该设备。请停止开发服务器（`npm run dev`），然后运行 `npm run build` 以提供构建后的资源。

cli-lib-update-json-unsupported = 执行 `update --yes` 应用更新时不支持 --json。请在仅检查更新的 `yerd update` 命令中使用此选项
cli-lib-update-channel-set = 更新渠道已设为 { $channel }
cli-lib-unexpected-setting-channel = 设置更新渠道时收到意外响应
cli-lib-unexpected-checking-updates = 检查更新时收到意外响应
cli-lib-unexpected-staging-update = 准备更新时收到意外响应
cli-lib-unexpected-starting-install = 开始安装时收到意外响应
cli-lib-unexpected-polling-install = 查询安装进度时收到意外响应
cli-lib-unexpected-starting-login = 开始登录时收到意外响应
cli-lib-unexpected-polling-login = 查询登录进度时收到意外响应
cli-lib-update-stable-unknown = 未知
cli-lib-update-prerelease-force = 当前使用的预发布版 { $current } 高于稳定版 { $stable }，暂不支持自动降级。请手动重新安装稳定版
cli-lib-update-prerelease = 当前使用的预发布版 { $current } 高于稳定版 { $stable }，将保留当前版本（待支持降级后可使用 --force 强制降级）
cli-lib-update-up-to-date = 已是最新版本（{ $current }）
cli-lib-update-unverified = 无法验证更新信息：更新服务器的数据与其签名不匹配。请几分钟后重试。
cli-lib-update-the-update = 更新包
cli-lib-update-downloading = 正在下载并验证 { $target }…
cli-lib-update-applier-failed = 应用更新的任务失败：{ $cause }
cli-lib-install-cancelled = 已取消安装
cli-tinker-no-site-here = 当前目录位于 Yerd 站点之外，请指定站点名，例如 `yerd tinker my-app -e 'User::count()'`
cli-tinker-read-stdin-failed = 无法从标准输入读取代码：{ $error }
cli-tinker-cancelling = 正在取消运行（再次按 Ctrl-C 可停止等待）
cli-tinker-cancelled = 已取消运行
cli-tinker-unexpected = 守护进程返回了意外响应
cli-open-unknown-site = 未找到名为“{ $site }”的站点。请运行 `yerd sites` 查看已登记的站点。
cli-open-no-site-here = 当前目录位于 Yerd 站点之外，请指定站点名，例如 `yerd edit my-app`
cli-open-opened = 已在 { $app } 中打开 { $site }
cli-open-opened-system-editor = 已使用系统默认应用打开 { $site }
cli-open-opened-system-terminal = 已在默认终端中打开 { $site }
cli-open-system-default = 系统默认应用
cli-open-fell-back = { $missing } 未安装，已改用 { $app }；可在设置中选择其他应用
cli-open-unexpected = 守护进程返回了意外响应
cli-lib-login-cancelled = 已取消登录
cli-lib-backup-unreadable = 无法读取备份文件 { $path }：{ $cause }
cli-lib-backup-not-file = 无法读取备份文件，{ $path } 并非文件
cli-lib-db-restore-needs-yes = 替换数据库需要确认。若要以非交互方式执行，请加上 --yes 后重新运行
cli-lib-db-restore-confirm = 要替换数据库 { $name } 吗？若数据库已存在，系统会先为其当前状态创建快照，再删除并重建数据库，然后执行恢复。输入“是”或“yes”确认：
cli-lib-db-restore-confirm-no-snapshot = 要替换数据库 { $name } 吗？恢复前将删除并重建数据库，且不会为当前状态创建快照。输入“是”或“yes”确认：
cli-lib-db-drop-needs-yes = 删除数据库需要确认。若要以非交互方式执行，请加上 --yes 后重新运行
cli-lib-db-drop-confirm = 要删除数据库 { $name } 吗？此操作无法撤销。输入“是”或“yes”确认：
cli-lib-db-snapshot-delete-needs-yes = 删除快照需要确认。若要以非交互方式执行，请加上 --yes 后重新运行
cli-lib-db-snapshot-delete-confirm = 要删除数据库 { $name } 的快照 { $id } 吗？此操作无法撤销。输入“是”或“yes”确认：
cli-lib-s3-drop-bucket-needs-yes = 删除存储桶需要确认。若要以非交互方式执行，请加上 --yes 后重新运行
cli-lib-s3-drop-bucket-confirm = 要删除存储桶 { $name } 及其中的所有对象吗？此操作无法撤销。输入“是”或“yes”确认：
cli-lib-db-snapshot-keep-saved = 已保存。从下一次创建快照起，每个数据库保留 { $count } 个未命名快照
cli-lib-path-unresolvable = 无法解析 { $path }：{ $cause }
cli-lib-cwd-unresolvable = 无法解析当前目录：{ $cause }
cli-lib-creating-app = 正在 { $path } 中创建 { $name }
cli-lib-link-no-name = 无法从“{ $path }”推断站点名，请运行 `yerd link <name> { $path }` 手动指定
cli-lib-doctor-daemon-down-title = 守护进程未运行
cli-lib-doctor-daemon-down-detail = 无法通过 IPC 套接字连接到 Yerd 守护进程。
cli-lib-doctor-daemon-down-remedy = 启动守护进程：yerdd
cli-lib-php-path-hint = → 请确保 { $path } 已加入 PATH，以便使用 `php` 命令
cli-lib-php-path-provides = {"  "}（还提供 `php<ver>` 和用于 pcov 代码覆盖率分析的 `phpcover`/`php<ver>cover`）
cli-lib-php-path-shadowed = {"  "}提示：`php` 当前指向 { $existing }。请将 { $path } 移到 PATH 中更靠前的位置以优先使用它

## Site scoping and secrets (site_scope.rs, secret.rs)

cli-scope-daemon-unavailable = 无法连接 Yerd 守护进程检查站点指定的 PHP 版本，将使用全局默认版本
cli-secret-stdin-unreadable = 无法从标准输入读取令牌：{ $cause }
cli-secret-missing = 缺少令牌，请通过参数或标准输入提供
