# Node.js {#node-js}

Yerd 会把 [Node.js](https://nodejs.org)（含 `npm` 和 `npx`）作为独立的版本并排安装到自己的数据目录中，这样不同项目就能使用不同的版本，无需 `nvm`、Homebrew 或系统级安装。其中一个版本是**全局默认版本**；项目可以通过 `.nvmrc` 或 `.node-version` 文件，或者已保存的站点偏好，指定另一个版本。

## 在桌面应用中 {#in-the-desktop-app}

从侧边栏打开 **Node** 页面：

<ThemedImage light="/images/node-versions-light.webp" dark="/images/node-versions-dark.webp" alt="Node 页面：Node 24.11.1（默认版本，LTS Krypton，被 7 个站点使用）和 Node 22.21.0（LTS Jod，2 个站点），“站点选择 Node 版本的顺序”卡片，以及“使用其他版本的站点”，其中列出使用 Node 22 的 api.test 和 crm.test，以及缺少 Node 18 的 legacy-app.test" />

- **刷新**和**安装**位于页面工具栏中。一条横幅提示：直接运行的 `node`、`npm` 和 `npx` 始终使用全局默认版本。
- **已安装版本**列出每个版本，并带有标签：全局默认版本上有一颗星，还有它的 LTS 代号，以及在本次会话中加载过版本索引后（通过**安装**或**刷新**）显示的**当前版本**或 **EOL**。**使用情况**统计解析到该版本的站点数，**更新**表示该主版本有更新的补丁版本待安装。每一行的 `⋯` 菜单提供**更新至 …**、**设为默认**和**卸载…**。守护进程每 12 小时会随 PHP 更新检查一起检查更新的补丁版本（仅在已安装某个 Node 版本时进行；只发通知，除版本索引外不会下载任何内容）。待安装的更新会显示为侧边栏 **Node** 项上的计数、托盘图标上的红点，以及一个打开此页面的托盘菜单项**更新 Node**。**刷新**会立即检查。
- **站点选择 Node 版本的顺序**显示解析顺序（`.nvmrc`、`.node-version`、已保存的偏好，然后是全局默认版本），**使用其他版本的站点**列出 Node 版本与默认版本不同的每个站点，并注明版本的来源。若某个站点的文件或偏好指定了未安装的版本，它会带着红色标签列出。
- **安装**会打开一个对话框，其中的下拉列表列出你尚未安装的版本系列，最新的排在最前，每项显示其最新补丁版本、LTS 代号，已停止支持的主版本还带有 **EOL** 徽标；默认选中最新的受支持 LTS 版本。已停止支持的主版本默认隐藏，除非打开**显示已停止支持的版本**。对话框中的一个开关可以改为输入确切的版本号。不提供低于 9 的主版本。如果无法获取发布计划，列表仍会加载，只是不带 EOL 徽标。

<ThemedImage light="/images/node-install-light.webp" dark="/images/node-install-dark.webp" alt="“安装 Node 版本”对话框，带有指定版本和已停止支持版本两个开关，默认选中 Node 26（LTS Lithium）" />

- 安装在后台进行，并显示实时日志；**隐藏**会关闭日志而安装继续进行，操作指示器会持续跟踪它。在安装完成前，其他版本操作均不可用。第一个安装的版本会成为全局默认版本。
- **更新**会安装该主版本的最新补丁版本并替换旧版本：指向旧版本的全局默认版本和已保存的站点偏好会改为新的补丁版本，然后卸载旧的补丁版本。若项目的 `.nvmrc` 或 `.node-version` 固定了旧的确切版本，会显示常规的安装提示。升级后 Yerd 首次启动时，每个主版本只保留已安装的最新补丁版本，并移除所有更早的并排补丁版本（不只是之前更新遗留的那些）；指向被移除补丁版本的已保存偏好会改为保留下来的版本。
- **卸载**会移除单个版本。在还装有其他版本时，如果移除某个版本会导致全局默认版本无法解析（例如默认版本是指向它的确切版本号），则无法移除它，请先设置另一个默认版本。允许移除最后一个版本，这会清除默认版本。只解析到被移除版本的已保存站点偏好会被清除；确认对话框会先列出这些站点，它们将回退到项目文件或全局默认版本。

## 按站点设置版本 {#per-site-versions}

站点页面中每个站点的详情面板，在其环境卡片里都有一行 **Node 版本**：选择一个版本作为已保存的偏好，或选择**默认**来清除偏好（此时由项目文件和全局默认版本决定）。下方一行说明构建使用哪个版本以及原因；当项目文件优先于已保存的偏好时会显示警告。可提交的 [`.yerd.toml`](./project-file#node-precedence) 也可以通过它的 `node` 键设置此偏好。PATH 中的 `node` 和 `npm` 仍使用全局默认版本；在项目目录中运行 `yerd exec node …` 或 `yerd exec npm …` 即可使用站点的版本。不会自动安装任何版本：当项目文件或已保存的偏好指定了未安装的版本时，这一行会显示错误，并提供一个**安装 Node X** 按钮，可当场安装（显示实时进度），还有一个指向 Node 页面的链接。

<ThemedImage light="/images/node-site-selectversion-light.webp" dark="/images/node-site-selectversion-dark.webp" alt="api.test 的详情面板：Node 版本 24 已保存为偏好，并警告项目的 .nvmrc（22）优先" />

通过**新建站点**创建 Laravel 站点时，只要安装了两个或更多版本，其“选项”步骤就会出现 **Node 版本**选择器：构建会使用所选版本，并将其保存为新站点的偏好。

<ThemedImage light="/images/node-newsite-version-light.webp" dark="/images/node-newsite-version-dark.webp" alt="新建 Laravel 站点的“选项”步骤，Node 版本选择了 Node 22.21.0" />

## 通过命令行 {#from-the-command-line}

可以通过 CLI 并排安装和选择 Node 版本：

```sh
yerd install tool node 24
yerd install tool node lts/iron
yerd node use 24
yerd node use 22 --site blog
yerd node unset --site blog
yerd node uninstall 22.9.0
yerd exec npm install
```

`yerd exec node`、`npm` 和 `npx` 会依次遵循项目的 `.nvmrc` 或 `.node-version`（包括 `lts/*` 和 `lts/<codename>`，例如 `lts/iron`）、项目已保存的偏好，然后是全局默认版本。`PATH` 中直接运行的 `node`、`npm` 和 `npx` 始终使用全局默认版本；在项目中运行 `yerd exec npm …` 即可使用项目的版本。通过 CLI 安装时会实时输出进度，并保留现有的默认版本。`yerd uninstall tool node` 会移除所有版本，并清除默认版本和所有站点偏好。参见 [Node 版本命令](../reference/cli/tooling#node-versions)和[解析规则](../reference/cli/exec#node-resolution)。

## 文件位置 {#where-things-live}

| 路径 | 内容 |
|---|---|
| `{data}/tools/node-versions/<version>/` | 一个解压后的 Node 版本（并排存放）。 |
| `{data}/tools/node/node-<ver>-<os>-<arch>/` | 旧式的单版本 Node 安装，仍可使用。 |
| `{data}/bin/{node,npm,npx}` | `PATH` 命令转发程序（shim），指向全局默认版本。 |

下载内容在解压前会根据该版本的 `SHASUMS256.txt` 进行校验。`{data}` 是 Yerd 的每用户数据目录（`yerd status` 会显示它）；请按照[开发工具](./tooling#put-yerd-s-bin-directory-on-your-path)中的说明，把 `{data}/bin` 加入 `PATH`。

## 另请参阅 {#see-also}

- [Node 版本命令](../reference/cli/tooling#node-versions)：CLI 命令。
- [Node 版本解析](../reference/cli/exec#node-resolution)：`yerd exec` 如何选择版本。
- [配置：Node 偏好](../reference/configuration#node-preferences)。
- [开发工具](./tooling)：Composer、Bun、pnpm、Laravel 安装器和 WP-CLI。
