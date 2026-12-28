### Daemon (yerdd) services messages (keys: daemon-*).

## Services (services.rs)

daemon-services-listing-unreachable = 无法连接到服务分发源：{ $error }
daemon-services-mongodb-feed-unreachable = 无法连接到 MongoDB 下载列表：{ $error }
daemon-services-mongodb-feed-timeout = 无法连接到 MongoDB 下载列表：{ $seconds } 秒内未收到响应
daemon-services-clickhouse-feed-rate-limited = 无法列出 ClickHouse 版本：此网络已用完 GitHub 每小时 60 次的未认证请求额度，请求被拒绝；请稍后再试
daemon-services-clickhouse-feed-unreachable = 无法连接到 GitHub 上的 ClickHouse 版本列表：{ $error }
daemon-services-clickhouse-feed-timeout = 无法连接到 GitHub 上的 ClickHouse 版本列表：{ $seconds } 秒内未收到响应
daemon-services-elasticsearch-feed-unreachable = 无法连接到 Elastic 的 Elasticsearch 下载服务：{ $error }
daemon-services-elasticsearch-feed-timeout = 无法连接到 Elastic 的 Elasticsearch 下载服务：{ $seconds } 秒内未收到响应
daemon-services-downgrade-refused = { $name } 无法从 { $current } 回退到 { $target }：其数据文件夹已由较新版本写入。请安装更新的 { $major }.x 补丁，或改为切换到其他主版本。
daemon-services-not-versioned = 服务 { $id } 不支持按版本安装
daemon-services-no-versions = 服务 { $id } 没有可切换的版本
daemon-services-not-per-site = 服务 { $id } 不是站点专用服务
daemon-services-requires-site = 此服务需要关联站点
daemon-services-unknown-site = 未知的站点 { $site }
daemon-services-site-not-laravel-artisan = 站点 { $site } 不是 Laravel 应用（缺少 artisan 文件）
daemon-services-site-not-laravel = 站点 { $site } 不是 Laravel 应用
daemon-services-instance-exists = { $id } 已存在
daemon-services-instance-stale = { $name } 仍保留着之前安装时的设置。请打开“诊断”并选择“执行安全修复”（或运行 `yerd doctor fix`）清除这些设置，然后再次添加 { $name }。
daemon-services-port-reserved = 端口 { $port } 已预留
daemon-services-no-free-port = 没有可用端口
daemon-services-relink-persist-failed = 重新关联后保存配置
daemon-services-no-linked-site = 该站点专用实例尚未关联站点
daemon-services-port-in-use = 端口 { $port } 已被占用
daemon-services-no-secondary-port = 服务 { $id } 没有可设置的原生端口
daemon-services-native-port-zero = 原生端口不能为 0
daemon-services-managed-directive = { $key } 由 Yerd 管理：{ $hint }
daemon-services-read-log-failed = 读取 { $id } 的日志失败：{ $error }
daemon-services-exited-unexpectedly = 服务意外退出，请查看日志了解详情
daemon-services-version-not-installed = 尚未安装任何版本的 { $name }。请运行 `yerd service install { $id } <version>`（通过 `yerd service available` 查看可用版本）
daemon-services-update-none = { $id } 已是其发行系列的最新补丁版本
daemon-services-update-rollback-failed = 之前的版本 { $version } 也无法重新启动
daemon-services-update-config-changed = { $id } 的配置版本在更新期间发生了变化，因此未进行任何切换；请重新运行更新
daemon-services-update-restore-failed = 无法将配置版本恢复为 { $previous }；它仍然是 { $version }
daemon-services-config-invalid = 配置验证失败：{ $error }
daemon-services-config-persist-failed = 保存配置失败：{ $error }
daemon-services-unknown-service = 未知的服务 { $id }
daemon-services-unknown-type = 未知的服务类型 { $id }
daemon-services-no-overrides = { $name } 不支持覆盖配置
daemon-services-log-tail = 服务日志的最后几行：
daemon-services-check-override = 请检查 { $path } 并运行 `yerd service logs { $id }`

## Databases (db_admin.rs)

daemon-db-unknown-service = 未知的服务 { $id }
daemon-db-not-sql = { $service } 不提供 SQL 数据库服务
daemon-db-start-first = 请先启动 { $id }，数据库管理需要正在运行的服务器
daemon-db-missing-tool = 此 { $service } 构建未包含 { $tool }
daemon-db-refuse-drop-system = 已拒绝删除系统数据库 { $name }
daemon-db-refuse-restore-system = 已拒绝覆盖还原系统数据库 { $name }
daemon-db-create-file-failed = 创建 { $path } 失败：{ $error }
daemon-db-open-failed = 打开 { $path } 失败：{ $error }
daemon-db-run-failed = 运行 { $path } 失败：{ $error }
daemon-db-write-failed = 写入 { $path } 失败：{ $error }
daemon-db-dump-read-failed = 读取 { $tool } 的导出数据失败：{ $error }
daemon-db-finalise-failed = 无法将文件保存至最终路径 { $path }：{ $error }
daemon-db-feed-failed = 无法将 { $path } 的内容传给客户端：{ $error }
daemon-db-await-failed = 等待 { $tool } 时出错：{ $error }
daemon-db-await-restore-failed = 等待还原完成时出错：{ $error }
daemon-db-dump-no-pipes = 导出工具未提供标准输入输出管道
daemon-db-restore-no-pipes = 还原客户端未提供标准输入输出管道
daemon-db-client-failed = 数据库客户端因错误退出
daemon-db-refuse-import-system = 已拒绝导入到系统数据库 { $name }
daemon-db-source-not-file = { $path } 不是文件
daemon-db-source-not-gzip = { $path } 以 .gz 结尾，文件内容并非 gzip 格式
daemon-db-source-not-sql = { $path } 不包含 SQL 文本（文件为空或包含二进制数据）
daemon-db-busy = { $name } 已有其他操作正在运行
daemon-db-part-cleanup-failed = 快照已保存，无法移除临时文件 { $path }：{ $error }
daemon-db-source-sniff-budget = 已拒绝处理 { $path }：前 1 MiB 解压后不足 8 KiB，无法检查文件内容
daemon-db-not-found = 数据库 { $name } 不存在
daemon-db-source-unexpected-gzip = { $path } 使用 gzip 压缩，请将文件重命名为以 .gz 结尾
daemon-db-decompress-failed = 解压 { $path } 失败：{ $error }
daemon-db-progress-read = 已读取 { $done }，共 { $total }
daemon-db-progress-written = 已写入 { $done }
daemon-db-partial-restore = { $name } 可能只还原了一部分
daemon-db-snapshot-name-empty = 快照名称不能为空
daemon-db-snapshot-name-too-long = 快照名称最多 64 个字符
daemon-db-snapshot-name-bad-start = 快照名称必须以字母或数字开头
daemon-db-snapshot-name-bad-char = 快照名称包含无效字符 { $char }，仅允许使用字母、数字、- 和 _
daemon-db-snapshot-db-unsafe = 数据库名称 { $name } 无法用作快照文件夹的名称
daemon-db-snapshot-invalid-id = 快照 ID 无效
daemon-db-snapshot-exists = 快照 { $id } 已存在
daemon-db-snapshot-not-found = 找不到快照 { $id }
daemon-db-snapshot-saved = 已保存快照 { $id }（{ $size }）
daemon-db-snapshot-pruned = 已清理 { $count } 个旧快照
daemon-db-snapshot-prune-failed = 无法清理旧快照：{ $error }
daemon-db-safety-snapshot-saved = 已将 { $name } 的当前状态保存为快照 { $id }
daemon-db-safety-snapshot-failed = 无法在还原前为 { $name } 保存快照，因此数据库保持原样：{ $error }。使用 yerd CLI 时，可添加 `--no-snapshot` 直接还原
daemon-db-safety-snapshot-kept = 先前的状态已保存为快照 { $id }
daemon-db-snapshot-dir-failed = 创建 { $path } 失败：{ $error }
daemon-db-snapshot-list-failed = 列出 { $path } 中的内容失败：{ $error }
daemon-db-snapshot-delete-failed = 删除 { $path } 失败：{ $error }
daemon-db-snapshot-keep-invalid = 至少要保留 1 个快照
daemon-db-no-import = { $service } 的备份是原生 .zip 归档：无法为其导入或写出 SQL 转储
daemon-db-native-restore-replaces = { $service } 归档会替换整个数据库；请使用替换方式恢复
daemon-db-refuse-default = 已拒绝删除或覆盖 { $service } 的默认数据库 { $name }
daemon-db-reserved-name = { $name } 以 "__yerd_old" 结尾，{ $service } 恢复时会用这个后缀保存被替换的数据库；请换一个名称
daemon-db-restore-old-exists = 已存在名为 { $name } 的数据库，是之前一次恢复留下的；请检查其内容并删除后再恢复
daemon-db-restore-rollback-failed = 之前的数据无法移回，现保存在数据库 { $name } 中
daemon-db-restore-move-aside-failed = 恢复前无法将 { $name } 移到一旁；没有做任何更改
daemon-db-restore-moved-despite-error = 服务器报告了错误，但数据已移动，现位于数据库 { $name } 中
daemon-db-restore-move-aside-unknown = 无法确定 { $db } 是否已移动到 { $name }；请检查这两个数据库
daemon-db-restore-partial-drop-failed = 无法删除部分恢复的数据库 { $name }
daemon-db-restore-old-kept = 之前的数据可能在数据库 { $name } 中
daemon-db-restore-old-drop-failed = 恢复已完成，但无法删除之前的副本 { $name }；检查后请自行删除
daemon-db-source-not-archive = { $path } 不是 { $service } 备份归档（.zip）
daemon-db-path-not-utf8 = { $path } 不是有效的 UTF-8 路径

## S3 buckets (s3_admin.rs)

daemon-s3-unknown-service = 未知的服务 { $id }
daemon-s3-start-first = 请先启动 { $service }，管理存储桶需要正在运行的网关：yerd service start { $id }
daemon-s3-credentials-missing = 缺少凭据文件，请重启 { $id }
daemon-s3-build-client-failed = 构建 S3 客户端失败：{ $error }
daemon-s3-request-failed = S3 网关请求失败：{ $error }
daemon-s3-reply-failed = S3 网关响应出错：{ $error }
daemon-s3-no-error-body = S3 网关返回了 HTTP { $status }，响应中缺少 S3 错误正文
daemon-s3-objects-undeletable = 无法删除存储桶 { $name } 中的对象
daemon-s3-bucket-exists = 名为 { $name } 的存储桶已存在
daemon-s3-no-bucket = 找不到名为 { $name } 的存储桶

## PHP install progress (php_install.rs)

daemon-php-install-resolving = 正在解析 PHP 版本 { $version }…
daemon-php-install-found = 已找到 PHP { $version }，正在下载…
daemon-php-install-finalising = 正在完成安装…

## Yerd self-update (self_update.rs)

daemon-update-install-mode-unknown = 无法确定安装方式：{ $error }
daemon-update-fetch-failed = 无法获取发布版本（网络离线或请求受限）
daemon-update-unverified = 无法验证更新信息：更新服务器的数据与其签名不匹配。请几分钟后重试。
daemon-update-up-to-date = 已是最新版本
daemon-update-target-vanished = 内部错误：已解析的目标版本已不存在
daemon-update-no-artifact = 没有可安装的构建产物：{ $error }
daemon-update-artifact-download-failed = 构建产物下载失败：{ $error }
daemon-update-signature-download-failed = 签名下载失败：{ $error }
daemon-update-checksums-download-failed = 校验和下载失败：{ $error }
daemon-update-checksum-failed = 校验和验证失败：{ $error }
daemon-update-signature-failed = 签名验证失败：{ $error }
daemon-update-unsafe-filename = 发布文件名不安全：{ $name }
daemon-update-staging-dir-failed = 无法创建更新暂存目录：{ $error }
daemon-update-write-artifact-failed = 无法暂存构建产物：{ $error }
daemon-update-write-signature-failed = 无法暂存签名：{ $error }
daemon-update-config-invalid = 配置验证失败：{ $error }
daemon-update-config-save-failed = 配置保存失败：{ $error }
