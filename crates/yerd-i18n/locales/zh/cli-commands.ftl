### yerd CLI daemon, init and processes commands (keys: cli-commands-*).

## yerd daemon

cli-commands-daemon-unsupported-os = `yerd daemon` 仅支持 macOS 和 Linux。
cli-commands-daemon-install-unsupported-os = `yerd daemon install` 仅支持 macOS 和 Linux。
cli-commands-daemon-start-unsupported-os = `yerd daemon start` 仅支持 macOS 和 Linux。
cli-commands-daemon-package-install = 当前 yerd 属于桌面应用，守护进程由该应用管理。`yerd daemon install` 用于无界面安装。
cli-commands-daemon-linux-install-as-root = 请以当前用户身份直接运行 `yerd daemon install`。此命令注册的是 systemd 用户服务，请省略 sudo。
cli-commands-daemon-systemd-unsafe-path = { $path } 中含有空白字符或 % $ " ' \ 中的字符，systemd 的 ExecStart= 会改写该路径。请通过安装脚本的 YERD_INSTALL_DIR 选择不含这些字符的新路径，重新安装后重试。
cli-commands-daemon-linux-desktop-installed = 已安装桌面应用（{ $path }），守护进程由该应用管理。请先卸载其中一套安装。
cli-commands-daemon-unit-other-install = { $unit } 已在运行另一套 Yerd 安装中的 { $exec }（可能来自桌面应用）。请先卸载那套安装。
cli-commands-daemon-unit-foreign = { $unit } 已存在且由其他程序写入。请删除后重试。
cli-commands-daemon-no-user-manager = 无法连接此用户的 systemd --user 管理器，因而无法注册守护进程。请登录完整的用户会话或启用 linger 后重试。当前运行的守护进程会继续运行。
cli-commands-daemon-unit-not-writable = { $error }。当前运行的守护进程会继续运行。
cli-commands-daemon-install-needs-root =
    注册守护进程开机自启需要 root 权限。请运行：
    {"  "}sudo { $yerd } daemon install
cli-commands-daemon-install-needs-sudo-uid = 请从守护进程应使用的用户账号运行 `yerd daemon install`，并通过 sudo 提权。
cli-commands-daemon-macos-desktop-installed = 已安装桌面应用（位于 /Applications 或 ~/Applications 中的 Yerd.app），守护进程由该应用管理。请先卸载其中一套安装。
cli-commands-daemon-macos-desktop-agent = 桌面应用已为该用户向 launchd 注册守护进程。请先卸载桌面应用。
cli-commands-daemon-job-other-account = 守护进程任务已注册到另一个账号（{ $user }，运行 { $yerdd }）。请先卸载那套安装。
cli-commands-daemon-hand-started-running = 你手动启动的守护进程仍在运行。请先以当前用户身份直接运行 `yerd daemon stop`，省略 sudo。
cli-commands-daemon-job-other-install = 已注册的守护进程任务以 { $user } 身份运行另一套安装中的 { $yerdd }。请使用那套安装的 yerd 启动，或运行 `sudo <this yerd> daemon install` 重新注册。
cli-commands-daemon-job-unreadable = 无法将已注册守护进程任务的 plist 识别为 Yerd 写入的文件。请运行 `sudo <this yerd> daemon install` 重新注册。
cli-commands-daemon-job-not-registered = 尚未注册无界面守护进程任务。请先运行 `sudo { $yerd } daemon install`。
cli-commands-daemon-start-needs-sudo-uid = 请在守护进程使用的用户账号下，通过 sudo 运行 `yerd daemon start`。
cli-commands-daemon-run-as-user = 守护进程以当前用户身份运行，请直接运行 `yerd daemon { $verb }`，省略 sudo。
cli-commands-daemon-start-needs-root =
    守护进程已注册为 launchd 系统任务，启动需要 root 权限。请运行：
    {"  "}sudo { $yerd } daemon start
cli-commands-daemon-linger-hint =
    linger 已关闭，守护进程只在登录期间运行。若需在无人登录时开机自启，请运行：
    {"  "}sudo loginctl enable-linger { $user }
cli-commands-daemon-stopped = 守护进程已停止。
cli-commands-daemon-still-running = 发送停止请求后，守护进程仍在运行。
cli-commands-daemon-no-unit-dir = 无法确定 systemd 用户单元目录（未设置 $HOME）。
cli-commands-daemon-cannot-read = 无法读取 { $path }：{ $error }
cli-commands-daemon-yerdd-missing = 缺少 { $path }。请通过安装脚本重新安装。
cli-commands-daemon-old-did-not-exit = 旧的守护进程尚未退出。请停止它后重试。
cli-commands-daemon-register-failed = 注册守护进程失败：{ $error }
cli-commands-daemon-register-failed-not-restarted = 注册守护进程失败：{ $error }；无法重新启动守护进程：{ $restart }
cli-commands-daemon-system-unit-other-yerdd = { $unit } 运行的是 { $exec }，而不是此安装的 { $yerdd }，因此在此运行 `yerd update` 不会更新正在运行的守护进程
cli-commands-daemon-registered-systemd = 已注册 systemd 用户服务 `yerd`（{ $unit }），运行 { $yerdd }。
cli-commands-daemon-running = 守护进程正在运行。
cli-commands-daemon-linger-on = linger 已启用。守护进程会在开机时自动启动，无需登录。
cli-commands-daemon-start-failed = 启动守护进程失败：{ $error }
cli-commands-daemon-started = 守护进程已启动。
cli-commands-daemon-registered-launchd = 已注册 launchd 系统任务 { $label }（{ $plist }）。守护进程以 { $user } 身份运行，并会开机自启。
cli-commands-daemon-already-running = 守护进程已在运行。
cli-commands-daemon-no-parent-dir = { $path } 没有上级目录。
cli-commands-daemon-cannot-create = 无法创建 { $path }：{ $error }
cli-commands-daemon-cannot-write = 无法写入 { $path }：{ $error }
cli-commands-daemon-cannot-write-to = 无法写入 { $path }：{ $error }
cli-commands-daemon-helper-failed = yerd-helper 无法注册守护进程任务（退出代码 { $code }）。
cli-commands-daemon-helper-signalled = yerd-helper 已被信号终止。

## yerd init

cli-commands-init-answer-yes-or-no = 请输入 y、yes 或“是”，或输入 n、no 或“否”。
cli-commands-init-no-cwd = 无法确定当前目录：{ $error }
cli-commands-init-aborted = 操作已中止（{ $error }）。
cli-commands-init-applying = 正在应用 { $file }
cli-commands-init-no-file = 当前目录没有 { $file }。请在终端运行 `yerd init` 创建。
cli-commands-init-nothing-written = 没有写入任何内容。
cli-commands-init-exported = 已将 { $site } 的设置导出到 { $file }
cli-commands-init-export-no-site = 没有站点使用此文件夹，因此没有可导出的内容。请先在此处运行 `yerd link` 或 `yerd init`。
cli-commands-init-unexpected-reading = 读取 { $file } 时收到意外响应。
cli-commands-init-processes-intro = { $file } 定义了 { $count } 条命令，Yerd 将以你的用户身份为此站点运行这些命令：
cli-commands-init-site-root = 站点根目录
cli-commands-init-process-line = { $name }（{ $kind }，{ $mode }，工作目录 { $cwd }）
cli-commands-init-allow-processes = 允许为此站点运行这些命令？
cli-commands-init-node-pin-note = { $file } 已指定 Node { $selector }。此文件中的版本有优先权。
cli-commands-init-ask-site-name = 站点名称
cli-commands-init-invalid-site-name = { $name } 不是有效的站点名称。
cli-commands-init-ask-php = PHP 版本
cli-commands-init-ask-https = 通过 HTTPS 提供服务？
cli-commands-init-ask-node = Node 版本（留空表示不管理，输入 `{ $clear }` 清除设置）
cli-commands-init-ask-services = 服务（用逗号分隔的 engine[@version] 列表，例如 mysql@8.4, redis）
cli-commands-init-ask-domains = 额外域名（省略顶级域名，用逗号分隔，例如 admin.acme, *.acme）
cli-commands-init-ask-extensions = 所需的 PHP 扩展（用逗号分隔，例如 redis, imagick）
cli-commands-init-confirm-write = 写入并应用 { $file }？
cli-commands-init-domain-has-tld = { $domain } 已包含 .{ $tld } 后缀。请输入省略顶级域名的部分。
cli-commands-init-service-listed-twice = { $engine } 重复列出。
cli-commands-init-unexpected-starting = 启动{ $what }时收到意外响应。
cli-commands-init-unexpected-polling = 查询{ $what }进度时收到意外响应。
cli-commands-init-job-cancelled = 已取消{ $what }。
cli-commands-init-cancelling = 正在取消{ $what }（再次按 Ctrl-C 停止等待）。
cli-commands-init-cancel-failed = 无法取消{ $what }：{ $problem }
cli-commands-init-unexpected-response = 收到意外响应。

## yerd processes

cli-commands-processes-must-be-positive = 值必须大于零。
cli-commands-processes-not-a-count = { $value } 不是整数或 `default`。
cli-commands-processes-not-a-switch = { $value } 不是 on、off 或 default。
cli-commands-processes-not-a-readiness = { $value } 不是 tcp:<port>、file:<path>、delay:<secs> 或 default。
cli-commands-processes-tcp-port-zero = tcp 端口必须大于零。
cli-commands-processes-not-a-tcp-port = { $value } 不是 TCP 端口。
cli-commands-processes-file-needs-path = file: 后须指定路径。
cli-commands-processes-delay-zero = delay 必须大于零。
cli-commands-processes-not-seconds = { $value } 不是有效的秒数。
cli-commands-processes-not-a-signal = { $value } 不是 term、int 或 quit。
cli-commands-processes-not-a-field = { $value } 不在以下选项中：{ $fields }
cli-commands-processes-nothing-to-change = 没有要修改的设置。请至少传入一个参数（参见 yerd processes edit --help）。
cli-commands-processes-invalid-name = 进程名称 { $name } 无效：{ $error }
cli-commands-processes-invalid-process = 进程无效：{ $error }
cli-commands-processes-no-such-process = 站点 { $site } 中没有名为 { $name } 的进程。
cli-commands-processes-none-for-site = { $site } 尚未配置进程。
cli-commands-processes-none = 尚未配置进程。
cli-commands-processes-origin-site = 站点
cli-commands-processes-origin-default = 默认
cli-commands-processes-on = 开启
cli-commands-processes-off = 关闭
cli-commands-processes-site-header = { $site }：{ $phase }，空闲超时 { $minutes } 分钟（{ $idle_origin }），隧道／局域网唤醒{ $wake }（{ $wake_origin }）
cli-commands-processes-error = 错误：{ $error }
cli-commands-processes-none-defined = 尚未定义进程。
cli-commands-processes-col-name = 名称
cli-commands-processes-col-kind = 类型
cli-commands-processes-col-mode = 模式
cli-commands-processes-col-state = 状态
cli-commands-processes-col-pid = PID
cli-commands-processes-col-command = 命令
cli-commands-processes-detail-ready = 就绪条件：{ $ready }
cli-commands-processes-detail-cwd = 工作目录：{ $cwd }
cli-commands-processes-detail-stop = 停止方式：发送 { $signal }，{ $secs } 秒后强制终止
cli-commands-processes-detail-restarts = 重启次数：{ $count }
cli-commands-processes-detail-exit-code = 退出代码：{ $code }
cli-commands-processes-phase-cold = 未启动
cli-commands-processes-phase-warming-up = 正在预热
cli-commands-processes-phase-ready = 已就绪
cli-commands-processes-phase-failed = 失败
cli-commands-processes-phase-stopping = 正在停止
cli-commands-processes-state-stopped = 已停止
cli-commands-processes-state-starting = 正在启动
cli-commands-processes-state-running = 运行中
cli-commands-processes-state-exited = 已退出
cli-commands-processes-state-failed = 失败
cli-commands-processes-state-stopping = 正在停止
cli-commands-processes-defaults-title = 站点进程默认设置：
cli-commands-processes-built-in = （内置）
cli-commands-processes-built-in-was = （内置值：{ $value }）
cli-commands-processes-no-log-output = 暂无日志输出。
cli-commands-processes-starting = 正在启动 { $site } 的进程，并等待就绪…
cli-commands-processes-restarting = 正在重启 { $site } 的 { $name }，并等待就绪…

cli-commands-adminer-open-failed = 无法打开浏览器（{ $error }）。请在 30 秒内手动打开上方的 URL
cli-commands-adminer-domain-in-use = 已被 { $owner } 使用，因此 Adminer 不在此域名上提供服务。请使用 `yerd adminer domain <domain>` 更改
cli-commands-adminer-domain-set = Adminer 现已在 { $domain } 上提供服务
cli-commands-adminer-domain-saved = 域名已保存：Adminer 安装后将在 { $domain } 上提供服务

## 从其他工具导入设置
cli-commands-link-import-hint = { $path } 包含来自 { $tools } 的设置。在该文件夹中运行 `yerd init` 即可导入。
cli-commands-park-import-hint = 此处有 { $count } 个项目包含来自 { $tools } 的设置。
cli-commands-park-import-bulk = `yerd migrate { $tool }` 会导入 { $name } 在本机上知道的所有站点。若只想导入单个项目，请在其文件夹中运行 `yerd init`。
cli-commands-park-import-each = 请在每个项目文件夹中运行 `yerd init` 来导入。
cli-commands-init-no-file-detected = 当前目录没有 { $file }，但此文件夹包含来自 { $tools } 的设置。请在终端运行 `yerd init` 导入，或运行 `yerd migrate <工具>` 导入某个工具知道的所有站点。
cli-commands-init-import-found = 此文件夹包含来自 { $tools } 的设置。
cli-commands-init-import-pick = 从哪个工具导入？
cli-commands-init-import-pick-invalid = 请输入 1 到 { $count } 之间的数字。
cli-commands-init-import-preview = 它们将以如下内容写入 { $file }：
cli-commands-init-import-confirm = 导入这些设置？（选择否会启动向导）
cli-commands-migrate-unexpected = 导入计划请求收到了意外的回复
cli-commands-migrate-not-found = 本机上未找到 { $tool } 的安装。
cli-commands-migrate-unreadable = 在本机上找到了 { $tool } 的安装，但无法读取：
cli-commands-migrate-parked-heading = 停放的文件夹：
cli-commands-migrate-already-parked = 已停放
cli-commands-migrate-sites-heading = 站点：
cli-commands-migrate-proxies-heading = 代理：
cli-commands-migrate-notes-heading = 未导入：
cli-commands-migrate-not-imported = 未导入：
cli-commands-migrate-action-link = 将被链接
cli-commands-migrate-action-already = 已是 Yerd 站点
cli-commands-migrate-action-parked = 由其停放的文件夹提供服务
cli-commands-migrate-writes = 写入 { $file }
cli-commands-migrate-has-file = 已有 { $file }，保持不变
cli-commands-migrate-applies-file = 已有 { $file }，将应用它
cli-commands-migrate-skipped = 已跳过：{ $reason }
cli-commands-migrate-https = HTTPS
cli-commands-migrate-nothing = 没有可导入的内容。
cli-commands-migrate-confirm = 导入 { $sites } 个站点、{ $parked } 个停放的文件夹和 { $proxies } 个代理？
cli-commands-migrate-processes-intro = 有 { $count } 个站点声明了进程。Yerd 会为你运行这些命令：
cli-commands-migrate-allow-processes = 允许运行这些命令？
cli-commands-migrate-declined = 未导入任何内容。
cli-commands-migrate-dry-run = 试运行：未做任何更改。请在终端运行 `yerd migrate { $tool }` 进行确认，或加上 `--yes` 直接导入。
cli-commands-worktree-needs-value = { $flag } needs a value
cli-commands-worktree-no-site = the current directory is not inside a site; name one with `--site`
cli-commands-worktree-isolate-share = `share` does not isolate the database; use `yerd worktree db share`
cli-commands-worktree-ready = { $path } is ready.
cli-commands-worktree-none = No worktrees.
cli-commands-worktree-col-parent = PARENT
cli-commands-worktree-col-branch = BRANCH
cli-commands-worktree-col-database = DATABASE
cli-commands-worktree-col-path = PATH
cli-commands-worktree-kept = Kept database { $database } (branch { $branch }); add the branch again with `--db reuse` to use it.
cli-commands-worktree-removed = Removed the worktree. Its branch was kept.
cli-commands-worktree-database-kept = Kept the database { $database }.
cli-commands-worktree-database-dropped = Dropped the database { $database }.
cli-commands-worktree-ask-database = Use the kept database (reuse), start it over and lose its data (reset), or use the main site's (share)?
cli-commands-worktree-ask-remove = Remove { $path }? Any SQLite database file in the folder is deleted too.
cli-commands-worktree-ask-drop = Also drop the database { $database }?
cli-commands-worktree-ask-discard = Discard the uncommitted changes and remove it anyway?
