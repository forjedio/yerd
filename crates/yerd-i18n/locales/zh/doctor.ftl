### yerd doctor diagnoses (keys: doctor-*).

doctor-bin-not-on-path-title = PATH 中缺少 Yerd 的 bin 目录
doctor-bin-not-on-path-detail = 已安装开发工具。请将 Yerd 的 bin 目录加入 PATH，以便在终端中使用相关命令。
doctor-all-good-title = 所有检查均已通过
doctor-all-good-detail = 守护进程、端口、DNS、CA 和 PHP 均正常。

doctor-proxy-unreachable-title = 无法连接出站代理
doctor-proxy-unreachable-default = 已配置的代理
doctor-proxy-unreachable-detail = Yerd 通过 { $proxy } 下载文件和检查更新，该代理未接受连接。
doctor-proxy-pac-title = 无法使用代理自动配置
doctor-proxy-pac-detail = 系统使用 PAC 脚本或 WPAD 选择代理。Yerd 无法解析这些规则，当前使用直连。请手动设置代理，或在本机运行 px 等支持 PAC 的代理并让 Yerd 使用它。

doctor-ca-not-trusted-title = 本地 CA 尚未受信任
doctor-ca-not-trusted-detail = 在信任本地 CA 之前，访问 HTTPS 站点时会出现证书警告。
doctor-browser-untrusted-title = 浏览器尚未信任本地 CA
doctor-browser-untrusted-detail-macos = Firefox 使用独立于系统钥匙串的证书库。将本地 CA 添加到该证书库之前，访问 .{ $tld } 站点时会出现 HTTPS 警告。
doctor-browser-untrusted-detail-other = Brave、Chrome 和 Firefox 使用独立于系统的证书库。将本地 CA 添加到相应证书库之前，访问 .{ $tld } 站点时会出现 HTTPS 警告。
doctor-certutil-missing-title = 无法配置浏览器信任（缺少 certutil）
doctor-certutil-missing-detail-macos = 要让浏览器信任本地 CA，请先运行 `brew install nss`（Homebrew）或 `sudo port install nss`（MacPorts）安装 certutil，再重新执行信任操作。
doctor-certutil-missing-detail-other = 要让浏览器信任本地 CA，请先安装 certutil，再重新执行信任操作。对应的软件包为 libnss3-tools（Debian/Ubuntu/Zorin）、nss-tools（Fedora）或 nss（Arch）。在 macOS 上请运行 `brew install nss`。
doctor-php-ca-title = PHP 尚未信任本地 CA
doctor-php-ca-detail = 在重建 CA 证书包之前，PHP 向 .{ $tld } 站点发起的 HTTPS 请求会报 cURL 错误 60。若重建后仍然失败，请重启 Yerd。
doctor-resolver-missing-title = 尚未安装解析器
doctor-resolver-missing-detail = *.{ $tld } 的查询尚未转发到 Yerd 的 DNS 服务（{ $addr }）。
doctor-resolver-elsewhere-title = 解析器指向了其他地址
doctor-resolver-elsewhere-detail = *.{ $tld } 的查询被转发到 { $actual }，而不是 Yerd 的 DNS 服务（{ $addr }）。
doctor-stale-resolver-title = .{ $tld } 的解析器已过时
doctor-stale-resolver-detail = { $path } 中仍安装着 *.{ $tld } 的 Yerd 解析器，但 Yerd 现在使用的是 .{ $current }。
doctor-tld-not-resolving-title = TLD 未解析到 Yerd
doctor-tld-not-resolving-detail-macos = { $host } 未解析到本机，尽管 *.{ $tld } 的解析器已指向 Yerd。macOS 可能仍在返回缓存的结果，或者 VPN 或 DNS 描述文件覆盖了该解析器。
doctor-tld-not-resolving-detail-other = { $host } 未解析到本机，尽管 *.{ $tld } 的解析器已指向 Yerd。系统解析器可能绕过了它：/etc/resolv.conf 应指向 systemd-resolved 的存根（127.0.0.53）或 NetworkManager 的 dnsmasq，而 VPN 或自定义 DNS 设置也可能覆盖它。

doctor-no-php-title = 尚未安装任何 PHP 版本
doctor-no-php-detail = 请先安装一个 PHP 版本，以便为站点提供服务。
doctor-default-php-missing-title = 尚未安装默认 PHP 版本
doctor-default-php-missing-detail = 尚未安装配置中指定的默认版本 PHP { $version }。
doctor-fpm-failed-title = PHP-FPM 进程池异常
doctor-fpm-failed-detail = PHP { $version } 的 FPM 进程池未运行。
doctor-fpm-failed-remedy = 运行 `yerd doctor fix` 自动修复，或运行 `yerd use { $version }` 重启
doctor-service-failed-title = 服务异常
doctor-service-failed-detail = { $service } 服务未运行。
doctor-service-failed-remedy = 运行 `yerd service restart { $id }` 重启
doctor-stale-service-title = 残留的服务设置
doctor-stale-service-detail = { $service } 未安装，但 Yerd 仍保留着之前安装时的设置，因此无法通过“添加服务”再次添加。“执行安全修复”会清除这些设置，数据会保留。

doctor-override-title = 请检查服务配置覆盖项
doctor-override-detail-key = { $path } 第 { $line } 行：{ $key } - { $problem }
doctor-override-detail = { $path } 第 { $line } 行：{ $problem }
doctor-override-remedy = 编辑 { $path }（Yerd 会保留你的修改），然后运行 `yerd service restart { $id }`

doctor-php-update-title = PHP 有可用更新
doctor-php-update-detail = PHP { $version } 可更新至 { $latest }。
doctor-symlink-off-title = 符号链接保护已关闭
doctor-symlink-off-detail = 所有站点的代理都会提供通过符号链接指向站点目录外的文件。使用公共隧道时，这可能会暴露站点根目录外的文件。请在桌面应用的“设置 > 安全”中重新启用保护。
doctor-no-sites-title = 尚未配置站点
doctor-no-sites-detail = 当前没有站点在提供服务。
doctor-no-sites-remedy = yerd park <dir>（或 yerd link <name> <dir>）
doctor-resolver-backup-title = 已替换解析器文件
doctor-resolver-backup-detail = 安装 .{ $tld } 解析器时替换了 /etc/resolver 中的原有文件，原文件已备份到 { $path }。取消解析器提权时将自动恢复原文件，你也可以删除备份。

doctor-dns-busy-title = Yerd 的 DNS 端口已被占用
doctor-dns-busy-detail = 其他进程占用了 DNS 端口（{ $port }），Yerd 无法绑定该端口。请释放或更换端口，以便 Yerd 解析 *.{ $tld } 域名。
doctor-dns-busy-remedy = 请释放该端口，或在“设置 ▸ 应用端口”中修改 Yerd 的 DNS 端口，然后重启。修改端口后，请重新执行信任操作，让系统解析器指向新端口。
doctor-foreign-listener-title = 其他进程正在使用端口 80/443
doctor-foreign-listener-detail = 其他程序正在监听特权 Web 端口（80/443）。请先停止该程序，以便 Yerd 在这些端口上为 .{ $tld } 站点提供服务。
doctor-foreign-listener-remedy = 停止其他 Web 服务器（如 Apache、nginx 或 Valet），然后运行 `sudo yerd elevate ports`
doctor-web-unbound-title = 所有站点均无法访问
doctor-web-unbound-detail = Yerd 无法绑定 Web 端口（HTTP { $http }、HTTPS { $https }），可能是端口已被其他进程占用。目前所有 .{ $tld } 站点均无法访问。
doctor-web-unbound-remedy = 请释放这些端口，或在“设置 ▸ 应用端口”中修改 Yerd 的备用端口，然后重启守护进程。
doctor-fallback-title = 尚未绑定特权端口
doctor-fallback-detail = HTTP { $http_requested }→{ $http_bound }，HTTPS { $https_requested }→{ $https_bound }。使用 80/443 端口需要提权，当前通过非特权端口提供服务。
doctor-fallback-detail-redirect = { " " }已安装 Yerd 端口重定向（launchd 端口转发器或旧版 Yerd 的 pf 重定向），但端口 80 的请求未到达 Yerd。
doctor-fallback-detail-foreign = { " " }这台 Mac 上的其他程序正在响应端口 80/443 的请求，可能是 Yerd 的局域网转发器（拒绝来自本机的连接），也可能是其他 Web 服务器。
doctor-other-server-remedy = 运行 sudo yerd elevate ports。若有其他 Web 服务器（Apache、nginx 或 Valet）占用 80/443 端口，请先停止它，再重新运行 sudo yerd elevate ports
doctor-fallback-remedy-lan = 运行 sudo yerd elevate ports（若要供局域网设备访问，再运行 sudo yerd elevate lan）
doctor-redirect-stale-title = 端口重定向配置已过期
doctor-redirect-stale-detail = 端口转发器将 80 转发到 { $http_target }、443 转发到 { $https_target }，而 Yerd 正在监听 { $http } 和 { $https }。因此，即使守护进程正在运行，本机的 HTTP/HTTPS 请求也会失败。
doctor-redirect-stale-remedy = 若最近改过端口，请先重启守护进程，然后运行 sudo yerd elevate ports。若已开启局域网模式，还需运行 sudo yerd elevate lan
doctor-lan-stale-title = 局域网重定向配置已过期
doctor-lan-stale-detail = 局域网端口转发器将 80 转发到 { $http_target }、443 转发到 { $https_target }，而 Yerd 正在监听 { $http } 和 { $https }。因此，局域网内的其他设备会访问到无人监听的端口。
doctor-lan-stale-remedy = 运行 sudo yerd elevate lan（若主机的 80/443 端口转发配置也已过期，还需运行 sudo yerd elevate ports）。若守护进程仍占用特权端口，请先重启守护进程
doctor-legacy-redirect-title = 仍在使用旧版 pf 端口重定向
doctor-legacy-redirect-detail = 端口 80/443 仍通过旧版 Yerd 安装的 pf 规则重定向。OrbStack、Docker 或互联网共享可能导致该规则失效，且该规则会影响 iCloud 专用代理。请重新运行 elevate，切换至 launchd 端口转发器。
doctor-shadowed-title = 域名已被其他站点占用
doctor-shadowed-detail = { $site } 和 { $other } 使用了相同的域名，因此前者已从路由表中移除。目录扫描顺序可能决定保留哪个站点，重启 Yerd 后结果可能变化。
doctor-shadowed-remedy = 使用 `yerd domain remove` 或 `yerd domain primary` 为各站点设置唯一的域名
