---
description: 将 Laravel Herd、Laravel Valet、Lerd、Flock 和 EnvKit 中的站点设置导入 .yerd.toml，可以逐个项目导入，也可以一次导入所有站点，且不会改动其他工具。
---

# 从其他工具导入 {#importing-from-other-tools}

正在从 [Laravel Herd](https://herd.laravel.com)、[Laravel Valet](https://laravel.com/docs/valet)、[Lerd](https://github.com/lerd-env/lerd)、Flock 或 EnvKit 迁移过来？Yerd 会读取这些工具为每个项目保存的设置（PHP 版本、HTTPS、额外域名、服务，以及在能清晰对应时的进程），将其写入项目的 [`.yerd.toml`](./project-file)，然后应用该文件。其他工具自己的文件只会被读取：Yerd 从不编辑、停止或卸载它，因此你可以在试用 Yerd 时保留它，并随时切换回去。

有两种导入方式：

- **逐个项目导入**：通过关联对话框、站点的 ··· 菜单或 `yerd init`。
- **导入工具所知的全部内容**：使用站点页面上的**从…导入**按钮或 `yerd migrate <herd|valet|lerd|flock>`。这会托管该工具的托管目录、关联它的站点、写入每个项目的设置并重建它的代理。

无论哪种方式，你都会先看到预览，在你确认之前不会写入任何内容。

::: tip 请在卸载之前导入
请在其他工具的文件仍在磁盘上时运行导入。停止该工具（参阅[切换到 Yerd](./switching-to-yerd)）没有问题；删除它的设置目录则不行。
:::

## 各工具的导入会读取什么 {#what-each-tool-s-import-reads}

| 工具 | 按项目 | 全机范围（批量导入） |
| --- | --- | --- |
| Laravel Herd（macOS） | `herd.yml`、`.valetrc`、`.valetphprc` | Herd 的 Valet 目录：`config.json`（TLD 和托管目录）、它的 `Sites` 关联、`Certificates`，以及 `Nginx` 中的独立 PHP 和代理标记 |
| Laravel Valet（macOS） | `.valetrc`、`.valetphprc` | `~/.config/valet`：`config.json`（TLD 和托管目录）、它的 `Sites` 关联、`Certificates`，以及 `Nginx` 中的独立 PHP 和代理标记 |
| Lerd | `.lerd.yaml`（叠加 `.lerd.local.yaml`）、`.php-version` | `config.yaml`（TLD 和托管目录）和 `sites.yaml`（关联的站点） |
| Flock | 项目目录及其上级目录中的 `.flockrc` | `config.json`（TLD、托管目录、站点和代理） |
| EnvKit | `envkit.json`（叠加 `envkit.local.json`） | 不读取：EnvKit 只能逐个项目导入 |

Yerd 会在各工具默认保存这些文件的位置查找它们。Lerd 的文件位置遵循 `XDG_CONFIG_HOME` 和 `XDG_DATA_HOME`，Flock 的遵循 `FLOCK_HOME`，均以 Yerd 守护进程看到的值为准。

只有当 Herd 知道该目录（通过关联、托管目录或 `herd.yml`）时，`.valetrc` 和 `.valetphprc` 才算作 Herd 的设置；否则算作 Valet 的设置。Herd 和 Valet 的全机注册信息，以及因此依赖它们的批量导入（**从…导入**和 `yerd migrate`），仅在 macOS 上读取。从 `herd.yml`、`.valetrc` 或 `.valetphprc` 识别单个项目则在任何操作系统上都可行。

### 哪些能对应，哪些不能 {#what-maps-and-what-doesn-t}

每个工具自身的优先级都会保留。对于 Herd，独立的 PHP 版本优先于 `herd.yml`，后者优先于 `.valetphprc` 和 `.valetrc`。对于 Valet，独立的 PHP 版本优先于 `.valetphprc`，后者优先于 `.valetrc`。对于 Lerd，`.lerd.yaml` 优先于 `.php-version`，后者优先于 `sites.yaml`。域名会去掉其他工具的 TLD，成为 Yerd 的[额外域名](./sites)，因此 `admin.shop.test` 会变成 `admin.shop`。

| 工具 | 会导入 | 列为未导入 |
| --- | --- | --- |
| Herd | 站点名称、PHP、HTTPS、别名和额外关联，以及 `herd.yml` 中的服务 | `integrations`、`workspaces`、`app_server` 以及 Yerd 没有对应项的其他 `herd.yml` 键 |
| Valet | 站点名称、PHP、HTTPS、额外关联 | 自定义的 `LocalValetDriver.php` |
| Lerd | PHP、Node、HTTPS、域名、服务、Laravel `queue`、`schedule` 和 `horizon` 工作进程、自定义工作进程 | 自定义服务定义、`reverb` 和 `stripe` 工作进程、`public_dir`、FrankenPHP 和容器设置、`db`（不会创建数据库） |
| Flock | PHP、Node、HTTPS、别名和子域名 | 非 PHP 站点类型、`server`、`worker`、`reverb`、`root` |
| EnvKit | PHP、扩展、域名和别名、作为服务的数据库引擎、进程、调度器、队列工作进程 | `php.ini` 值、`tasks`、`hooks`、`web_server`、数据库本身、不安全的队列参数 |

每项未导入的设置都会连同原因一起列出，因此不会有任何东西悄无声息地消失。项目中的 `.nvmrc` 或 `.node-version` 始终优先于来自其他工具的 Node 版本，因为 Yerd 会自己读取这些文件。

::: info 已有的 `.yerd.toml` 始终优先
已有 `.yerd.toml` 的目录永远不会提供导入。如果想替换它，请先编辑或删除该文件。批量导入则会按原样应用已有的文件。
:::

## 逐个项目导入 {#one-project-at-a-time}

### 在桌面应用中 {#in-the-desktop-app}

打开 **新建站点 › 已有文件夹**（或命令面板中的**关联站点**）并选择项目。当其他工具有该项目的设置时，会出现一条横幅提示，并带有默认开启的**导入这些设置**开关。**查看将导入的内容**会打开预览：Yerd 将写入的 `.yerd.toml`，以及它没有导入的设置。如果有多个工具知道该目录，请先选择其中一个。关闭开关则会以常规方式关联该目录。

<ThemedImage light="/images/site-link-import-light.webp" dark="/images/site-link-import-dark.webp" alt="关联对话框：横幅提示该目录包含来自 Herd 的设置，“导入这些设置”开关已开启，并预览将写入的 .yerd.toml" />

对于 Yerd 已经在提供服务的站点（例如托管目录中的站点），当其他工具有它的设置时，列表中会显示一个小小的**导入**标签。此时它的 ··· 菜单中会有**从 {tool} 导入设置…**，它会打开同样的预览，并在你确认后写入并应用该文件。

<ThemedImage light="/images/site-import-settings-light.webp" dark="/images/site-import-settings-dark.webp" alt="站点的导入设置对话框，显示从 Lerd 转换而来的 .yerd.toml 以及未导入的设置" />

托管一个目录后，会有通知告诉你其中有多少项目为其他工具所知，并在本机上找到该工具的安装时提供批量导入。

### 在终端中 {#from-the-terminal}

在没有 `.yerd.toml` 的目录中，[`yerd init`](../reference/cli/init) 会在其向导之前提供导入：

```sh
cd ~/code/shop
yerd init
```

它会打印将要写入的文件以及未导入的设置，然后询问你。回答否则会改为启动常规向导。当目录包含其他工具的设置时，`yerd link` 和 `yerd park` 会打印一行提示。

## 一次导入所有站点 {#every-site-at-once}

站点页面上的**从…导入**，或 `yerd migrate`，会导入该工具在本机上知道的所有站点。Herd 和 Valet 仅在 macOS 上提供。

```sh
yerd migrate lerd
```

你会先看到计划：

- **停放的文件夹**：Yerd 将托管（或已经托管）的目录。
- **站点**：每个站点将如何处理：关联、已是站点，或由其托管目录提供服务，以及是否会写入 `.yerd.toml`，或应用目录中已有的那个。
- **代理**：重建为 Yerd [反向代理](./proxies)，如果原工具启用了 HTTPS，也会启用 HTTPS。
- **冲突**：例如另一个 Yerd 站点已经使用的名称。这些站点会被跳过并给出警告；其他一切照常进行。

<ThemedImage light="/images/sites-bulk-import-light.webp" dark="/images/sites-bulk-import-dark.webp" alt="“从其他工具导入”对话框，显示 Lerd 的托管目录、其站点及各自的处理方式、一个代理以及进程开关" />

在你确认之前不会有任何更改。没有终端时，`yerd migrate` 只打印计划；添加 `--yes` 可不经询问直接导入。`--json` 会打印计划，配合 `--yes` 时则打印任务结果。请参阅[命令参考](../reference/cli/sites#yerd-migrate)。

## 进程需要你的许可 {#processes-need-your-permission}

有些设置会变成[站点进程](./site-processes)，例如 Lerd 的队列工作进程或 EnvKit 的调度器。Yerd 以你的身份运行这些命令，因此只有在你允许时才会导入它们，与已提交的 `.yerd.toml` 的处理方式相同：

- 对于单个项目，进程信任对话框会在写入任何内容之前列出每条命令。
- 对于批量导入，一个**允许这些进程**开关（默认关闭）覆盖所有声明了进程的站点。CLI 只询问一次，默认为否。
- `yerd migrate --yes` 从不允许进程；每个站点的其余部分仍会导入。

Lerd 的 `custom_workers` 和 EnvKit 的 `processes` 等命令会按原样复制。在你通过进程信任提示批准之前，它们都不会运行。

## 另请参阅 {#see-also}

- [切换到 Yerd](./switching-to-yerd)：停止其他工具，把端口交给 Yerd
- [项目文件](./project-file)：`.yerd.toml` 包含什么，以及你的本地更改保存在哪里
- [站点](./sites)：托管站点和关联站点
- [`yerd init`](../reference/cli/init) 和 [`yerd migrate`](../reference/cli/sites#yerd-migrate)
