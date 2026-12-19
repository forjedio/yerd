### yerd CLI update, uninstall and elevate output (keys: cli-system-*).

## Shared step outcomes

cli-system-step-ok = 成功
cli-system-step-failed = 失败
cli-system-step-skipped = 已跳过（未配置）
cli-system-step-failed-exit = 失败（退出代码 { $code }）
cli-system-step-failed-signal = 失败（已被信号终止）
cli-system-helper-exited = yerd-helper 已退出，退出代码 { $code }
cli-system-helper-killed = yerd-helper 已被信号终止
cli-system-helper-exit-short = yerd-helper 退出代码 { $code }
cli-system-helper-killed-short = yerd-helper 已被终止

## yerd update --yes

cli-system-update-verification-failed = 更新验证失败：{ $error }
cli-system-update-unknown-kind = 守护进程返回了未知的待安装更新类型。
cli-system-update-applied-restarting = 已应用更新，Yerd 正在重启。
cli-system-update-failed = 更新失败：{ $error }
cli-system-update-kind-headless-daemon = 当前 yerd 与守护进程来自不同的安装。请使用无界面安装中的 `yerd update --yes`。
cli-system-update-kind-desktop-daemon = 当前 yerd 来自无界面安装，守护进程由桌面应用管理。请使用桌面应用的更新功能。
cli-system-update-daemon-restart-reported = 守护进程重启时报告：{ $error }。它可能会自动启动。
cli-system-update-applied-daemon-restarted = 已应用更新，守护进程已用新版本重启。
cli-system-update-applied-daemon-stopped = 已应用更新。守护进程当前已停止，下次启动时将使用新版本。
cli-system-update-installed-restart-failed = 更新已安装。重启守护进程失败：{ $error }。请运行 `yerd restart daemon` 加载新版本。
cli-system-update-daemon-dir-mismatch = 运行中的守护进程来自 { $daemon_dir }，当前 yerd 则来自 { $own_dir }。请使用守护进程所在安装中的 `yerd update --yes`。未执行任何更改。
cli-system-update-service-dir-mismatch = 守护进程服务运行的是 { $yerdd }，与当前 yerd（{ $dir }）来自不同的安装。请使用守护进程所在安装中的 `yerd update --yes`。未执行任何更改。
cli-system-update-port-capability-reset = 更新重置了 yerdd 的端口权限。要重新绑定 80/443，请运行 `sudo { $dir }/yerd elevate ports`，再运行 `{ $dir }/yerd restart daemon`。
cli-system-update-no-boot-id = 守护进程未报告启动 ID，无法确认重启。
cli-system-update-not-in-applications = Yerd 需要位于 /Applications 才能自动更新。请先从 { $path } 将它移过去。
cli-system-update-dir-not-writable = 当前用户无法写入 { $path }，且暂不支持提权更新。请使用 .dmg 重新安装。
cli-system-update-not-package-install = { $path } 不属于软件包安装位置（应位于 /usr/bin 下），无法从这里安装系统软件包。无界面安装可通过安装脚本重新安装。
cli-system-update-in-progress = { $path } 正在执行另一项更新。未执行任何更改。
cli-system-update-pkexec-failed = 特权安装（pkexec）失败或已取消。

## yerd uninstall

cli-system-uninstall-unix-only = 完整的 `yerd uninstall` 仅支持 Unix（macOS/Linux）。
cli-system-uninstall-aborted = 已中止。未执行任何更改。
cli-system-uninstall-daemon-job-failed = 无法移除无界面守护进程任务：{ $error }。其余内容均已保留。请解决此问题后重新运行 `yerd uninstall`。
cli-system-uninstall-residue-system-changes = `yerd elevate` 造成的系统更改（CA 信任、DNS 解析器、端口）。请参照上方的手动操作步骤。
cli-system-uninstall-removed-path-entry = 已从 { $path } 中移除 PATH 条目。
cli-system-uninstall-removed = 已移除 { $path }。
cli-system-uninstall-removed-symlink = 已移除符号链接 { $path }。
cli-system-uninstall-no-passwd-entry = 无法识别调用者（UID { $uid }），缺少 passwd 条目。
cli-system-uninstall-no-home = 无法确定主目录（未设置 $HOME）。
cli-system-uninstall-no-helper = 找不到用于撤销系统更改的 yerd-helper：{ $error }
cli-system-uninstall-step-remove-ca = 从系统信任存储中移除 CA
cli-system-uninstall-step-remove-resolver = 移除 *.{ $tld } 的 DNS 解析器条目
cli-system-uninstall-resolver-scan-failed = 无法列出 Yerd 的解析器文件，因此只移除了当前配置 TLD 的解析器：{ $error }
cli-system-uninstall-step-remove-forwarder = 移除端口转发器
cli-system-uninstall-step-remove-lan-forwarder = 移除局域网端口转发器
cli-system-uninstall-step-remove-daemon-job = 移除无界面守护进程任务
cli-system-uninstall-residue-ca-unknown = 系统信任存储中可能仍有 yerd CA（磁盘上没有可用于识别的证书）。请手动移除：{ $hint }
cli-system-uninstall-system-job-refusal = 守护进程已注册为 launchd 系统任务。请运行 `sudo { $yerd } uninstall`。
cli-system-uninstall-linger-note = { $user } 的 linger 仍处于启用状态。若其他服务无需此设置，请运行 `sudo loginctl disable-linger { $user }` 关闭。
cli-system-uninstall-residue-user-service = 正在停止并禁用 yerd 用户服务（{ $error }）
cli-system-uninstall-residue-deb = 通过 .deb 安装到系统的二进制文件。请运行 sudo apt purge yerd 移除。
cli-system-uninstall-residue-system-binaries = 系统路径中的二进制文件。请用包管理器移除。
cli-system-uninstall-needs-confirmation = 卸载需要确认。请添加 --yes 重新运行以跳过交互。
cli-system-uninstall-confirm-prompt = 确认卸载 yerd？输入 y、yes 或“是”继续：
cli-system-uninstall-header = 将为用户“{ $user }”卸载 yerd，并移除以下内容：
cli-system-uninstall-item-config = 配置：  { $path }
cli-system-uninstall-item-data = 数据：    { $path }  （证书、已安装的 PHP 版本、工具、下载文件）
cli-system-uninstall-item-cache = 缓存：   { $path }
cli-system-uninstall-item-path-entry = Shell 启动文件中的 yerd PATH 条目
cli-system-uninstall-item-service = Yerd 守护进程服务，以及 yerd / yerdd / yerd-helper / yerd-forward 二进制文件
cli-system-uninstall-item-system = `yerd elevate` 造成的系统更改（CA 信任、DNS 解析器、端口）
cli-system-uninstall-ca-hint-macos = 打开“钥匙串访问 › 系统”，删除“Yerd Local CA”证书
cli-system-uninstall-ca-hint-linux = 从信任锚中移除 yerd 的 CA，再运行 `sudo update-ca-certificates --fresh`（或 `update-ca-trust`）
cli-system-uninstall-warning-not-root = 警告：当前未以 root 身份运行（sudo）。
cli-system-uninstall-warning-body =
    撤销 `yerd elevate` 造成的系统更改需要 root 权限。
    卸载 yerd 后，其二进制文件将被删除，无法用它撤销更改。
    系统更改会保留。可中止操作并运行 `sudo yerd uninstall`，
    或在卸载后参照以下步骤手动撤销：
cli-system-uninstall-manual-ca = CA 信任：{ $hint }
cli-system-uninstall-ca-fingerprint = yerd CA 的 SHA-256 指纹：{ $fingerprint }
cli-system-uninstall-manual-ports-linux = 端口：    删除 yerdd 时会自动移除 setcap 授予的权限
cli-system-uninstall-done = yerd 已卸载。
cli-system-uninstall-done-with-leftovers = yerd 已卸载。以下内容需手动处理：
cli-system-uninstall-open-new-terminal = 请打开新终端，让 PATH 更改生效。

## yerd elevate

cli-system-elevate-unix-only = elevate 仅支持 Unix（macOS/Linux）。
cli-system-elevate-needs-root = elevate 需要 root 权限。请尝试运行 sudo yerd elevate。
cli-system-elevate-failed = 失败：{ $error }
cli-system-elevate-browser-trust = 浏览器证书信任（Brave / Chrome / Firefox）
cli-system-elevate-certutil-missing = 找不到 certutil，浏览器的信任设置未更新。
cli-system-elevate-certutil-install = 请先安装 certutil，再运行 `sudo yerd elevate trust`：
cli-system-elevate-browser-removed = 已从 { $succeeded }/{ $attempted } 个浏览器信任存储中移除。
cli-system-elevate-browser-none = 尚未找到浏览器证书存储。请打开一次浏览器，再运行 `sudo yerd elevate trust`。
cli-system-elevate-browser-trusted = 已在 { $succeeded }/{ $attempted } 个浏览器信任存储中设为受信任。
cli-system-elevate-browser-unexpected = 更新浏览器信任时收到意外响应：{ $response }
cli-system-elevate-browser-unreachable = 无法连接守护进程来更新浏览器信任。请检查守护进程是否在运行。
cli-system-elevate-caps-not-dropped = 无法自动移除 Linux 能力权限。
cli-system-elevate-caps-manual = 可手动运行 sudo setcap -r { $yerdd }。
cli-system-elevate-restart-for-ports = 请以当前用户身份重启 Yerd 守护进程，使 80/443 端口生效。
cli-system-elevate-setcap-reset-note = 软件包升级会重置 setcap 权限。升级后请重新运行 `elevate ports`。
cli-system-elevate-forwarder-live = 端口转发器已生效，无需重启守护进程。
cli-system-elevate-redirects-drop-port = 已启用 HTTPS 的站点会在几秒内从 HTTP→HTTPS 重定向中移除端口 :{ $port }。
cli-system-elevate-forwarder-not-reaching = 端口转发器已安装，80/443 的流量尚未到达 Yerd。如果 Apache、nginx 或 Valet 等其他 Web 服务器占用了 80/443，请停止该服务器，再运行 `sudo yerd elevate ports`。详见 `yerd doctor`。
cli-system-elevate-lan-forwarder-live = 局域网端口转发器已生效。其他设备可访问 { $ip } 的 80/443 端口。
cli-system-elevate-your-lan-ip = 本机局域网 IP
cli-system-elevate-provided = already provided by the system configuration
cli-system-elevate-skipped-unsupported = 已跳过（此主机不支持）
cli-system-elevate-linux-resolver-needs = 在 Linux 上配置解析器需要 systemd-resolved，或者安装了 dnsmasq 和 nmcli 的 NetworkManager。
cli-system-elevate-helper-exited = yerd-helper 已退出，退出状态为 { $code }
cli-system-elevate-helper-signal = yerd-helper 已被信号终止
cli-system-elevate-dns-health-unknown = 配置解析器前无法验证 Yerd 的 DNS 是否正常：{ $error }
cli-system-elevate-dns-unbound = Yerd 无法绑定 { $port } 端口，DNS 服务尚未启动。请释放该端口或修改 dns_port，重启 Yerd 后再以特权配置解析器。
cli-system-elevate-ports-no-revert = 无法撤销端口配置。
cli-system-elevate-no-web-ports-fallback = Yerd 无法绑定任何 Web 端口。请设置可用的备用端口并重启后再提权。
cli-system-elevate-lan-no-revert = Linux 上无需撤销 lan 的特权配置（setcap 权限会保留）。请运行 `yerd lan disable`。
cli-system-elevate-no-web-ports = Yerd 尚未在任何 Web 端口上提供服务。请设置可用的端口并重启后再提权。
cli-system-elevate-lan-ip-unknown = 局域网 IP 未知。请先运行 `yerd lan enable`，并使用 `yerd lan status` 检查状态。
cli-system-elevate-ports-remedy = 请重启守护进程（`yerd restart daemon`），使其绑定无需提权的端口，然后重新运行 `sudo yerd elevate ports`。如已启用局域网模式，也请重新运行 `sudo yerd elevate lan`。
cli-system-elevate-lan-remedy = 请重启守护进程（`yerd restart daemon`），使其绑定无需提权的端口，然后重新运行 `sudo yerd elevate lan`。重启后若主机的重定向尚未刷新，也请运行 `sudo yerd elevate ports`。
cli-system-elevate-needs-user-account = 请在自己的用户账号下通过 sudo 运行 elevate，或从应用中操作。
cli-system-elevate-declined-trust = yerd-helper 已拒绝请求。它无法确认要移除的证书属于 yerd，或输入未通过验证。
cli-system-elevate-declined = yerd-helper 已拒绝请求，因为验证失败。详情见上方消息。
cli-system-elevate-legacy-ports-removed = 已移除旧的 pf 端口重定向。请运行 `sudo yerd elevate ports` 恢复此 Mac 的 80/443 端口。
cli-system-elevate-legacy-lan-removed = 已移除旧的 pf 局域网重定向。请运行 `sudo yerd elevate lan` 恢复对 80/443 端口的局域网访问。
cli-system-elevate-privileged-port-held = 守护进程直接占用了特权端口（http { $http }，https { $https }）。{ $remedy }
cli-system-elevate-describe-trust = 正在将本地 CA 加入系统信任存储
cli-system-elevate-describe-untrust = 正在从系统信任存储中移除本地 CA
cli-system-elevate-describe-resolver = 正在将 *.{ $tld } 解析到 { $addr }
cli-system-elevate-describe-resolver-restore = 正在恢复先前的 *.{ $tld } 解析器（无备份时移除 yerd 配置的解析规则）
cli-system-elevate-describe-resolver-remove = 正在移除 *.{ $tld } 解析规则
cli-system-elevate-describe-setcap = 正在向 yerdd 授予 cap_net_bind_service
cli-system-elevate-describe-noop = （无需操作）
cli-system-elevate-describe-forwarder = 正在安装 launchd 端口转发器，80→{ $http }，443→{ $https }
cli-system-elevate-describe-forwarder-remove = 正在移除端口转发器
cli-system-elevate-describe-lan-setcap = 正在向 yerdd 授予 cap_net_bind_service（与 ports 相同）
cli-system-elevate-describe-lan-forwarder = 正在安装 launchd 局域网端口转发器，80→{ $http }，443→{ $https }
cli-system-elevate-describe-lan-forwarder-remove = 正在移除局域网端口转发器
cli-system-elevate-start-daemon-first = 请先启动 Yerd 守护进程，再重新运行。
cli-system-elevate-no-current-exe = 无法确定当前可执行文件：{ $error }
cli-system-elevate-exe-no-parent = 当前可执行文件没有上级目录。
cli-system-elevate-stat-failed = 无法获取 { $path } 的文件状态：{ $error }
cli-system-elevate-run-failed = 无法运行 { $path }：{ $error }
cli-system-elevate-not-owned = UID { $uid } 并非 { $path } 的所有者，已拒绝信任此文件。
cli-system-elevate-world-writable = { $path } 可被组用户或其他用户写入，已拒绝信任此文件。

cli-system-tld-needs-root = 更改 TLD 会修改系统 DNS 设置，需要 root 权限。请尝试运行 sudo yerd tld set <名称>。
cli-system-tld-reset-needs-root = 更改 TLD 会修改系统 DNS 设置，需要 root 权限。请尝试运行 sudo yerd tld reset。
cli-system-tld-invalid = “{ $tld }”不是有效的 TLD：请使用由字母、数字和连字符组成的单个标签
cli-system-tld-public = .{ $tld } 是公共顶级域名；请选择 yerd 这样的私有名称
cli-system-tld-reserved = .{ $tld } 是特殊用途名称，浏览器和解析器不会将其视为普通 TLD；请选择其他名称
cli-system-tld-numeric = .{ $tld } 看起来像数字，浏览器会把其下的站点名称当作 IP 地址；请选择包含字母的名称
cli-system-tld-punycode = .{ $tld } 是 IDNA（xn--）名称，Yerd 不支持；请选择 yerd 这样的普通名称
cli-system-tld-checking = 正在检查 Yerd 能否切换到 .{ $tld }
cli-system-tld-install = 正在将 *.{ $tld } 转发到 Yerd 的 DNS 服务（{ $addr }）
cli-system-tld-uninstall = 正在移除 *.{ $tld } 的解析器
cli-system-tld-commit = 正在将 Yerd 切换到 .{ $tld } 并重启
cli-system-tld-done = Yerd 现在通过 *.{ $tld } 提供站点。运行 `yerd doctor` 检查域名解析。
cli-system-tld-restart-unconfirmed = Yerd 已切换到 .{ $tld }，但未能确认重启（{ $cause }）；请运行 `yerd doctor`
cli-system-tld-outcome-unknown = 切换后守护进程停止响应，无法确定 TLD 是否已更改；请运行 `yerd doctor`
cli-system-tld-rolling-back = 正在回退到 .{ $tld }
cli-system-tld-rolled-back = 没有任何更改：Yerd 仍在使用 .{ $tld }
cli-system-tld-rollback-incomplete = 回退未能全部完成；请运行 `yerd doctor`，然后运行 `sudo yerd elevate resolver`
cli-system-tld-busy = 另一个 TLD 更改正在进行；请等待其完成后重试
cli-system-tld-lock-failed = 无法获取 TLD 更改锁 { $path }：{ $error }
cli-system-tld-lock-unsafe = 拒绝使用 TLD 更改锁 { $path }：它不是 root 拥有的普通文件
cli-system-tld-interrupted = 已中断：正在完成或回退 TLD 更改，请稍候
cli-system-tld-stage-timeout = 守护进程未在 { $seconds } 秒内响应
cli-system-tld-already-switched = 守护进程已在使用 .{ $tld }，因此不进行回退
