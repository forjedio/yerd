### Desktop app tray, native menus and window titles (keys: desktop-*).

desktop-tray-open = 打开 Yerd
desktop-tray-update-yerd = 更新 Yerd
desktop-tray-update-php = 更新 PHP
desktop-tray-update-node = 更新 Node
desktop-tray-daemon-running = ● 守护进程运行中
desktop-tray-daemon-stopped = ○ 守护进程已停止
desktop-tray-check-updates = 检查更新
desktop-tray-start-daemon = 启动守护进程
desktop-tray-restart-daemon = 重启守护进程
desktop-tray-stop-daemon = 停止守护进程
desktop-tray-default-php = 默认 PHP：
desktop-tray-new-laravel-site = 新建 Laravel 站点…
desktop-tray-link-site = 关联站点
desktop-tray-park-directory = 托管目录
desktop-tray-jump-to-site = 跳转到站点…
desktop-tray-mail = 邮件
desktop-tray-mail-unread = 邮件（{ $count }）
desktop-tray-mail-unread-many = 邮件（99+）
desktop-tray-dumps = 调试输出
desktop-tray-sites = 站点
desktop-tray-services = 服务
desktop-tray-about = 关于
desktop-tray-quit = 退出 Yerd
desktop-tray-starting = 正在启动…
desktop-tray-restarting = 正在重启…
desktop-tray-stopping = 正在停止…

desktop-menu-file = 文件
desktop-menu-edit = 编辑
desktop-menu-view = 显示
desktop-menu-window = 窗口
desktop-menu-close = 关闭
desktop-menu-minimize = 最小化
desktop-menu-zoom = 缩放
desktop-menu-about = 关于 { $app }
desktop-menu-services = 服务
desktop-menu-hide = 隐藏 { $app }
desktop-menu-hide-others = 隐藏其他
desktop-menu-quit = 退出 { $app }
desktop-menu-undo = 撤销
desktop-menu-redo = 重做
desktop-menu-cut = 剪切
desktop-menu-copy = 复制
desktop-menu-paste = 粘贴
desktop-menu-select-all = 全选
desktop-menu-fullscreen = 切换全屏

desktop-window-dumps = Yerd 调试输出
desktop-window-mails = 邮件

## Daemon start diagnostics hints (one actionable line each).

desktop-hint-pending-approval = 请在“系统设置 → 登录项”中允许 Yerd 运行，随后 Yerd 会自动连接。
desktop-hint-translocated = Yerd 正从临时位置运行。请将 Yerd.app 移至“应用程序”文件夹后重试。
desktop-hint-yerdd-missing = 找不到随应用安装的守护进程（yerdd）。请重新安装 Yerd。
desktop-hint-dns-port = 其他服务占用了 DNS 端口。请修改 yerd.toml 中的 `dns_port`，或停止占用该端口的解析器。
desktop-hint-already-running = 已有一个 Yerd 守护进程在运行。
desktop-hint-older-daemon = 后台仍在运行旧版 Yerd 守护进程，无法读取当前配置，可能是升级尚未完成。请在设置中关闭再重新开启守护进程登录项以重新注册，或移除旧版 Yerd.app。
desktop-hint-detached-spawn = 当前会话未检测到 systemd --user，守护进程已独立启动，下次登录时需手动启动。
desktop-hint-start-error = 启动出错：{ $error }
