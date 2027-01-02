# 开发环境

本页说明本地开发环境：在一个文件夹中运行 Apache 或 Nginx、PHP 与 MariaDB 或 MySQL，每个文件夹即一个站点，并提供 HTTPS。内容包括设置、服务器版本、站点地址、后台任务、从 Laragon 迁移、证书与常见问题。

开发环境通过 `haskone-dev` 命令或窗口中的 **Localhost** 页运行，见 [Localhost 页](#localhost-页)。

## Localhost 页

此页显示开发环境的状态、服务器及其版本、站点，以及妨碍运行的问题。页面有五个标签：概览、项目、问题（有发现时显示圆点）、软件与配置；AI 有[单独的页面](ai.md)。标题栏的搜索框筛选当前标签的内容。

更改开发环境的操作均由应用文件夹中的 `haskone-dev.exe` 执行。缺少该程序时，页面仍可显示开发环境，但不能启动或检查，此时页面给出说明，**启动 Localhost** 不可用。安装版自带该程序。免安装版只有应用本身，如需使用此页，把 `haskone-dev.exe` 放在同一文件夹中。

此页使用应用数据文件夹中的环境文件夹；设置了环境变量 `HASKONE_DEV_ROOT` 时，使用该变量指定的文件夹。

### 启动与停止服务器

每个标签的右上角显示状态与**启动 Localhost**、**停止 Localhost**、**在浏览器中打开**、**服务器文件夹**、**日志**按钮：

- **启动 Localhost**：按需设置环境文件夹，并在后台启动。关闭窗口后服务器继续运行。
- **停止 Localhost**：停止全部服务器，最后正常关闭数据库。
- **服务器文件夹**：打开环境文件夹。项目文件夹的按钮位于项目标签。
- **日志**：打开问题标签中的日志面板。

首次设置之前，概览显示一张卡片，注明将使用的文件夹（见[环境文件夹的位置](#环境文件夹的位置)），并提供以下选项：

- **设置**：创建文件夹，并在后台安装最新的 Apache、PHP 与 MariaDB，问题与软件标签显示安装进度。
- **其他文件夹**：选择其他位置。
- **使用 Laragon** 与**使用 XAMPP**：在 `C:\` 或 `D:\` 中找到相应文件夹时显示。确认后沿用其中的服务器与站点，并复制数据库，见[从 Laragon 或 XAMPP 迁移](#从-laragon-或-xampp-迁移)。

托盘图标的快捷面板有**本地服务器**一行，显示状态与**启动**或**停止**按钮，单击该行打开 Localhost 页。改用托盘菜单时，菜单中的**本地服务器**子菜单作用相同。二者仅在应用旁有 `haskone-dev.exe` 时显示。

### 日志面板

日志面板位于问题标签中检查结果的下方，按时间列出各服务器写下的请求、错误、PHP 警告与数据库消息，最新的在最前：

- **选择服务器**：在面板顶部选择后只显示该服务器的日志。在概览中选中服务器后单击**日志**，直接显示其日志。标题栏的搜索框同样筛选日志。
- **错误与警告**：只显示出错的条目。
- **查看全文**：单击一个条目显示全部内容（含调用堆栈），并可复制。
- **打开日志文件夹**：查看服务器写下的原文件。

面板不显示密码、密钥与网址的参数，用户文件夹写作 `%USERPROFILE%`。

### 概览

概览以文字显示服务器的状态，运行时附有地址与运行时间，下方是八张卡片：

| 卡片 | 内容 |
| --- | --- |
| 服务器 | 运行中的数量与总数 |
| CPU、内存 | 全部服务器的合计，附最近一分钟的曲线与峰值 |
| 今日请求 | 零点以来各项目处理的请求（按小时）与失败数（状态码 400 及以上） |
| 问题 | 检查发现的数量，单击打开问题标签 |
| 项目 | 项目数量与所用的域名，单击打开项目标签 |
| 数据库 | 数据库服务器文件的大小 |
| 磁盘空间 | 环境文件夹占用的空间，不含项目 |

CPU 与内存把各服务器的进程及其启动的进程相加，读数与进程页相同，曲线从打开页面时开始。请求数取自网站服务器的访问日志，不含起始页自身的请求。两项大小每五分钟重新读取一次。

窗口足够高且足够宽时，卡片下方另有两个面板：**今日请求**按小时显示柱形，并标出失败的请求；**各服务器内存**列出占用最多的五个服务器。

其下的表格先列出各服务器的名称、图标、状态、版本、端口、CPU 与内存，或失败的原因，再列出[在网络中共享的应用](ai.md#共享应用)及其地址，以及 phpMyAdmin 等工具。全部项目位于项目标签。窗口较宽时，**最近一分钟**一列显示 CPU 曲线。PHP 的各工作进程（`php-1`、`php-2` 等，站点指定的版本为 `php-8.3-1` 等）合为一行，显示数量、端口与合计读数。

单击列标题排序，数值列先从高到低，再从低到高，第三次恢复默认次序。单击一行或按 ↑、↓ 在旁边显示详情，窗口较窄时显示在下方，按 Esc 关闭。服务器的详情另有 CPU 曲线、进程 ID、运行时间、重启次数与**在进程页显示**。haskone AI 只占一行，包含运行本地模型的服务器。项目标签的操作方式相同。

### 项目

项目标签上方有五张卡片：项目、今日请求、问题、本地域名与数据库大小。右上角提供**启动 Localhost** 或**停止 Localhost**、**新建项目**与**打开项目文件夹**。

如需新建项目，单击**新建项目**，输入由小写字母、数字与连字符组成的名称，再单击**创建**或按 Enter。项目文件夹中随即出现同名文件夹，内含初始的 `index.php`，可立即通过 `http://<名称>.localhost` 访问。该操作等同于 `haskone-dev new <名称>`，不会覆盖已有的文件夹。

项目文件夹中的每个文件夹占一行，显示所用框架的图标（根据文件识别 Laravel、WordPress 等）、名称、地址与打开按钮。详情中有文件夹、PHP 版本下拉列表（Node 应用为**随服务器运行**），以及在代码编辑器中打开的按钮。

### 问题

问题标签列出 `diagnose` 的检查结果。打开页面时、每次启动或停止后，以及单击**重新检查**时进行检查；环境文件夹设置完成后才能检查。

应用可执行的操作附有**执行**按钮，执行前先确认，结束程序会标为危险操作。未安装的服务器附有**安装**按钮，安装 haskone 已知的最新版本。证书颁发机构尚未受信任时，**执行**会为当前用户添加信任，Windows 显示确认对话框。

### 配置

配置标签包含本地域名、网站服务器的 HTTP 与 HTTPS 端口、数据库端口、服务器文件夹与站点文件夹。运行期间不能更改服务器文件夹；更改后，原文件夹保持不变。

端口下拉列表提供常用端口，在 `haskone.toml` 中手动设置的端口作为附加选项显示。已被开发环境中其他服务器使用的端口不能选择。新的端口或文件夹在下次启动时生效。

此外有两个开关：

- **随 haskone 启动服务器**：打开应用时启动开发环境，已在运行时除外。
- **登录 Windows 时启动**：即**设置 → 启动与后台**中的同名设置。

## 设置开发环境

开发环境可下载所需的服务器，也可运行已有的服务器，例如 Laragon 或 XAMPP 文件夹中的版本。

### 创建环境文件夹

用 `cargo build -p haskone-cli --release` 构建命令（生成 `target\release\haskone-dev.exe`），再创建环境文件夹：

```powershell
haskone-dev --root D:\dev init
```

不指定 `--root` 时，环境文件夹取环境变量 `HASKONE_DEV_ROOT`，未设置则为 `%LOCALAPPDATA%\dev.haskone.app\dev`。`init` 创建以下文件夹与带注释的 `haskone.toml`：

```text
D:\dev\
  haskone.toml            端口、PHP 工作进程数、各服务器的安装位置
  bin\<服务器>\<版本>\      已安装的服务器，使用最新版本
  downloads\               下载的压缩包，供重新安装使用
  www\                     站点；http://localhost 的起始页列出全部站点
  etc\  data\  logs\  run\  ssl\  tmp\   由开发环境写入
```

### 添加服务器

每种服务器按以下三种方式之一查找：

- **从目录安装**：`haskone-dev install apache`、`install php` 与 `install mariadb` 下载并校验 haskone 已知的最新版本，再解压到环境文件夹，见[服务器版本](#服务器版本)。
- **手动解压**：把官方 ZIP 包解压到 `bin\apache\<版本>\`、`bin\nginx\<版本>\`、`bin\php\<版本>\` 与 `bin\database\<版本>\`（MariaDB 或 MySQL），使用版本最新的文件夹。
- **使用其他位置**：在 `haskone.toml` 对应小节中把 `home` 设为已有的安装位置，例如 `D:\laragon\bin\apache\httpd-2.4.66-win64-VS17`。这些文件夹只读取和运行，配置、数据与日志一律写入环境文件夹。

`install phpmyadmin` 与 `install composer` 添加[相应的工具](#phpmyadmin-与-composer)，`haskone-dev setup` 安装上述五项中缺少的部分。PHP 以 `php-cgi.exe` 运行，非线程安全（NTS）与线程安全版本均包含该程序；从目录安装的是 NTS 版本。同一 PHP 版本可同时在 Laragon 或 XAMPP 中运行：haskone 的 PHP 使用独立的操作码缓存。

### 启动与停止

| 命令 | 作用 |
| --- | --- |
| `start` | 检查安装与端口，写入配置，首次启动时创建数据库，再启动全部服务器并列出站点 |
| `stop` | 在另一个窗口中停止正在运行的环境：先停网站服务器，最后正常关闭数据库 |
| `start ai`、`stop ai` | 启动或停止 haskone AI；它与网站服务器分开运行。见[智能](ai.md) |
| `status` | 各服务器的状态、进程 ID、端口与重启次数 |
| `logs [名称]` | 服务器日志的末尾（`apache`、`nginx`、`php-1`、`database` 等）；不写名称时列出全部日志 |
| `sites` | 站点、地址及尚需完成的步骤 |
| `versions`、`install`、`use`、`remove` | 见[服务器版本](#服务器版本) |
| `import-laragon`、`import-xampp` | 见[从 Laragon 或 XAMPP 迁移](#从-laragon-或-xampp-迁移) |

`start` 停留在前台，按 Ctrl+C 停止开发环境。环境文件夹不是默认位置时，在命令前加 `--root <文件夹>`。服务器自行退出后会重新启动，间隔从 1 秒逐步增至 30 秒。2 分钟内退出 5 次后不再重启，`status` 显示其最后的退出代码。

## 服务器版本

haskone 内置服务器版本目录。Apache 来自 Apache Lounge，Nginx 来自 nginx.org，PHP 来自 windows.php.net。MariaDB 来自 archive.mariadb.org，MySQL 来自 Oracle 的 cdn.mysql.com。每个条目记录文件的 SHA-256，下载内容有任何差异时，在解压前拒绝。

| 命令 | 作用 |
| --- | --- |
| `versions [服务器]` | 列出目录中的版本、已安装的版本与正在使用的版本 |
| `install <服务器> [版本]` | 下载、校验并解压到 `bin\<服务器>\`；不写版本时安装最新版 |
| `use <服务器> <版本>` | 使开发环境运行该版本（在 `haskone.toml` 中设置 `home`） |
| `use php <版本> --site <名称>` | 仅为一个站点使用该版本的 PHP |
| `remove <服务器> <版本>` | 从 `bin\` 中删除未在使用的版本 |

服务器名称为 `apache`、`nginx`、`php`、`mariadb` 与 `mysql`（`database` 指 MariaDB）。`install php 8.3` 安装最新的 8.3 版本。`use` 也能识别 `home` 所指安装位置旁的版本，因此 `use php 8.3` 可找到 Laragon 文件夹中的 PHP 8.3。`use php default --site <名称>` 使站点恢复使用默认的 PHP。执行 `use` 后须重新启动开发环境。

下载经过系统代理设置，压缩包保存在 `downloads\` 中，重新安装时无需再次下载。

### MariaDB 与 MySQL

MariaDB 与 MySQL 属于同一类服务器，开发环境从 `bin\database\` 运行其中之一。**设置**安装 MariaDB。如需改用 MySQL，安装 8.4 或 9.7（长期支持版本），再单击其卡片上的使用按钮；也可运行 `haskone-dev install mysql` 与 `haskone-dev use mysql 8.4`。

二者使用各自的数据文件夹（`data\mariadb` 或 `data\mysql`），彼此看不到对方的数据库；如需迁移，用 phpMyAdmin 等工具导出再导入。新建的 MySQL 数据文件夹与 MariaDB 相同，含有无密码的 `root` 用户。

### 软件标签

Localhost 页的**软件**标签提供相同的操作。每种服务器一张卡片，注明正在使用的版本，并列出适用于本机系统的目录版本与目录之外的已安装版本。使用中的版本显示为绿色标记，其他版本显示以下按钮：

- **安装**：在后台下载、校验并解压，卡片显示下载进度。同一服务器安装期间，其他安装按钮不可用。安装失败时卡片显示原因，可再次安装。
- **使用**：下次启动时运行该版本，重新启动开发环境后生效。
- **移除**：确认后删除 `bin\` 中该版本的文件夹，压缩包保留在 `downloads\`。开发环境运行期间不可用，使用中的版本也不能移除。

在 `haskone.toml` 中关闭的服务器会注明已关闭，仍可安装其版本。从 `bin\` 之外的文件夹运行的服务器（例如 `home` 指向 Laragon）显示该文件夹。单个站点的 PHP 版本在项目详情中设置，见[为站点指定 PHP 版本](#为站点指定-php-版本)。

## 设置

每项设置都有默认值，`haskone.toml` 为空或不存在时同样可用。未知的设置会使启动报错。文件夹按相对于该文件的路径解析。

端口与站点文件夹也可通过命令更改。`haskone-dev settings` 显示当前值，`haskone-dev set http-port 8080` 更改其中一项。可用的名称为 `http-port`、`https-port`（0 表示关闭）、`database-port` 与 `www`。Localhost 页的配置标签运行相同的命令。`set` 保留文件中的注释，并拒绝开发环境中其他服务器已使用的端口。

```toml
www = "www"

[apache]
port = 80
https_port = 443   # 0 表示关闭 HTTPS
home = ""          # 为空时使用 bin\apache\ 中最新的文件夹

[nginx]
enabled = false    # 开启时在 [apache] 中设 enabled = false，或为 Nginx 指定其他端口
port = 80
https_port = 443
home = ""

[php]
port = 9100        # 第一个工作进程的端口，其余依次加一
workers = 4        # 1 至 32
home = ""

[database]
port = 3306        # MariaDB 或 MySQL，由文件夹决定
home = ""
data = ""          # 为空时使用环境文件夹中的 data\<mariadb|mysql>

[sites.shop]
php = "8.3"        # 此站点使用的 PHP；其他站点使用 [php]

[[workers]]
name = "shop-queue"
site = "shop"
command = "php artisan queue:work"
```

每个小节都可设 `enabled = false`。全部服务器只监听本机（127.0.0.1 与 ::1），因此 Windows 不会询问是否放行防火墙。数据库账户为无密码的 `root`，仅本机可连接。

## 站点与地址

Localhost 页把站点称为**项目**，命令行与 `haskone.toml` 中仍称站点。

`www` 下的每个文件夹即一个站点，站点名为文件夹名的小写形式。名称可包含字母、数字与连字符，其他文件夹会被跳过并显示原因。站点中有 `public` 或 `web` 文件夹时（Laravel、Symfony、Craft），以该文件夹为站点根目录。

### localhost 地址

站点 `shop` 的地址为 `http://shop.localhost` 与 `https://shop.localhost`，子域名（如 `api.shop.localhost`）同样可用。浏览器会把 `.localhost` 名称直接发往本机，因此这些地址无需管理员权限即可使用。

开发环境运行期间新增的文件夹可立即通过 `http://<文件夹>.localhost` 访问，此时直接使用文件夹本身与默认的 PHP。下次启动后，指定的 PHP 版本、`public` 文件夹、Node 应用、HTTPS 与 `.test` 名称生效。

### 起始页

`http://localhost` 显示起始页，布局与应用一致，包含以下部分：

- **概览**：服务器是否运行、地址与运行时间，以及八个读数：运行中的服务器、CPU、内存、今日请求、项目、本地域名、数据库与磁盘空间。
- **项目**：各项目及其地址，标题旁注明项目文件夹。项目达到七个时显示筛选框。
- **服务器**：每个服务器的名称、状态、版本、端口、运行时间、CPU 与内存。
- **智能**：本机正在运行的 AI 网关。
- **工具**：phpMyAdmin。

读数取自 `status.json`，开发环境运行时每 2 秒写入一次。请求与本地域名每 5 秒读取一次，文件大小每 5 分钟读取一次。CPU 为占整机的比例，内存为服务器及其启动的全部进程的工作集之和。右上角的按钮在系统、浅色与深色主题之间切换，浏览器会记住选择。标题栏、标签图标与页脚使用产品自身的名称、标志与标语，页脚另有品牌网站（品牌文件中的 `homepage`）与源代码的链接。

全部项目名称写入 hosts 文件后，项目首先显示本地域名的地址（如 `https://shop.test`），在此之前显示 `.localhost` 地址。链接在新标签页中打开：

| 地址 | 可用条件 |
| --- | --- |
| `http://<文件夹>.localhost` | 无需设置 |
| `<文件夹>.test` | 运行 `haskone-dev hosts` 写入 hosts 文件之后 |
| `localhost/<文件夹>` | 无需设置，指向同一文件夹 |

“智能”部分列出 haskone AI（端口 31415）、Ollama（11434）与 LM Studio（1234），注明无需密钥即可获得的模型数量，以及与 OpenAI 兼容的地址。每项附有复制地址的按钮，haskone AI 另有控制台链接。开发环境每 10 秒检查一次，仅访问 127.0.0.1，不发送需要密钥的请求。

起始页在每次启动时写入 `etc\landing\index.html`，更新 haskone 后，新的起始页在下次启动开发环境时生效。运行期间新增或移除项目文件夹时，两秒内重新写入，已打开的起始页随之刷新。在 `www` 中放置自己的 `index.php` 或 `index.html` 可取代起始页，`http://localhost/<文件夹>/` 仍指向该文件夹。

### test 地址与本地域名

除 `.localhost` 外，每个站点还有一个本地域名下的名称，默认为 `.test`。下拉列表提供为专用网络保留的 `.test`、`.internal` 与 `.home.arpa`，以及**自定义**。

自定义名称可以是上述域名下的名称（`shop.test`），或最多三段且公共网站不可能使用的名称（`acme`、`lan`）。以下名称不能使用，使 hosts 文件与证书颁发机构不会冒充真实网站：

- 以真实顶级域名结尾的名称，例如 `.dev`、`.app`、`.com`，按程序内置的 IANA 列表检查。浏览器会把 `.dev` 与 `.app` 发往互联网，并要求 HTTPS。
- 以 `.local` 结尾的名称，Windows 与其他设备将其用于多播 DNS。
- 以 `.localhost`、`.onion`、`.arpa`、`.example` 或 `.invalid` 结尾的名称。

在**本地域名**卡片中选择，或运行 `haskone-dev set domain internal`（即 `haskone.toml` 中的 `domain = "internal"`），下次启动时生效。

`shop.test`（或 `shop.internal`）需要在 Windows hosts 文件中添加条目。运行 `haskone-dev hosts`，或在**本地域名**卡片中单击**启用**，Windows 请求一次管理员批准，各站点的名称写入 hosts 文件中带标记的区块，并取代此前域名的名称。其他行保持不变，且只能写入本地域名下指向本机的名称。hosts 文件列出全部项目后，卡片显示已开启。

新增或重命名站点后须再次运行。hosts 文件不支持通配符，这些名称的子域名无法使用，子域名请改用 `.localhost`。

### 本地域名的 HTTPS

**本地域名**卡片同时管理 HTTPS：

1. HTTPS 关闭时，单击**开启 HTTPS**，HTTPS 端口设为 443（其他端口在配置标签中选择）。下次启动服务器时生成证书。
2. 单击**信任证书**，即运行 `haskone-dev trust`。Windows 确认后，为当前用户添加证书颁发机构，无需管理员权限。

证书受信任后，卡片显示 **HTTPS 已开启**，各项目显示并打开 `https://<项目>.<域名>` 地址。hosts 文件尚未列出名称时，项目显示 `.localhost` 地址；证书尚未受信任时，项目显示使用 HTTP 的本地域名（`http://<项目>.<域名>`）。

Firefox 仅在 `about:config` 中的 `security.enterprise_roots.enabled` 设为 `true` 时使用 Windows 证书。

证书颁发机构只能为 `.localhost`、三个保留域名与所选的自定义域名作保证，其名称约束禁止其他所有名称，因此信任它不会使任何人得以冒充真实网站。Laragon 的做法则是用一张自签名证书列出全部站点。

无法为所选域名作保证的旧颁发机构在下次启用 HTTPS 启动时停用，例如选择自定义域名之前创建的颁发机构。其证书保存在 `ssl\retired\`，密钥删除，并创建新的颁发机构，须重新信任。`haskone-dev untrust` 会把停用的颁发机构一并从 Windows 中移除。

### 为站点指定 PHP 版本

`[sites.<名称>] php` 为站点指定 PHP：安装在 `bin\php\` 中的版本（`"8.3"` 使用最新的 8.3 版本）或安装文件夹。每个指定的版本使用单独的一组 PHP 进程，端口排在 `[php]` 之后，且只处理相应站点的脚本。`haskone-dev use php 8.3 --site shop` 写入该设置，`use php default --site shop` 移除该设置。

在 Localhost 页中，项目详情的 PHP 下拉列表包含**默认**（附版本号）与 `bin\php\` 中已安装的各版本。选择后写入设置，并提示更改的内容，重新启动开发环境后生效。站点指定的版本未安装时，下拉列表会注明，可在**软件**标签中安装或改选其他版本。PHP 已关闭或尚未安装任何版本时，不显示下拉列表。

## phpMyAdmin 与 Composer

二者均来自版本目录。**设置**会安装它们，软件标签中各有一张卡片，提供**安装**与**移除**，始终使用已安装的最新版本。

phpMyAdmin 作为站点 `phpmyadmin` 提供，地址为 `http://phpmyadmin.localhost`，起始页附有链接，以无密码的 `root` 登录。每次启动时，haskone 写入 `config.inc.php`，包含数据库端口、保存在 `etc\phpmyadmin-secret` 中的登录密钥，以及 `tmp` 中的临时文件夹。如需保留自己的设置，删除该文件的第一行注释，此后 haskone 不再改写。`www` 中名为 `phpmyadmin` 的文件夹优先使用该名称。

Composer 使用开发环境自身的 PHP 与 `php.ini`，项目无需在 `PATH` 中提供 PHP。在项目文件夹中运行 `haskone-dev composer install` 或 `bin\composer.cmd`；把环境文件夹中的 `bin` 加入 `PATH` 后，可直接输入 `composer`。`bin\php.cmd` 以相同方式运行 PHP。两个文件在每次启动与安装后重新写入。

## haskone AI（AI 路由）

**haskone AI** 把各种 AI 集中到一个与 OpenAI 兼容的地址，某个提供商达到限额时自动改用下一个。它支持免费额度、付费 API 密钥（可设每日上限，在付费前停止），以及通过 `/v1` 地址添加的 Ollama、LM Studio、llama.cpp 或 vLLM 本地模型。

在软件标签中单击其卡片上的**安装**，或运行 `haskone-dev install ai`（约 160 MB）。**设置**不包含此项。

### 地址与控制台

haskone AI 与网站服务器分开启动和停止：使用[智能页](ai.md#启动与停止-haskone-ai)的**启动 haskone AI** 与**停止 haskone AI**，或运行 `haskone-dev start ai` 与 `haskone-dev stop ai`。其服务器名为 `ai`（日志为 `logs\ai.log`），仅监听 `http://127.0.0.1:31415`，不启动其托盘程序与窗口。数据库与加密密钥保存在环境文件夹的 `data` 中。

在智能页的**模型**标签中，通过[密钥](ai.md#密钥)添加提供商的密钥，再把应用与编程智能体指向 `http://127.0.0.1:31415/v1`，并使用该处显示的密钥。浏览器中的控制台提供相同的内容，可通过智能页或起始页的**控制台**打开，在本机自动登录。

控制台使用品牌的名称、标志与强调色，顶栏菜单旁的按钮在系统、浅色与深色主题之间切换，浏览器会记住选择。带品牌的副本由开发环境生成，路由更新时重新生成，已安装的程序保持不变。

```toml
[ai]
enabled = true     # false：保留安装但不运行
port = 31415
```

早期版本的设置文件以旧名称命名此节，仍可读取。各免费额度的使用受提供商条款约束，路由的开发者说明其用途为个人试验。

### 在智能页中管理

[智能页](ai.md)的**概览**在 haskone AI 运行时把它列在第一项，显示其读数，并提供**控制台**；供其他程序使用的地址位于**模型**标签的**密钥**中。未安装时，**智能体**标签的 hask 一行提供**安装**按钮。在 llama.cpp 运行期间安装时，须停止并重新启动 haskone AI，因为新的服务器仅在启动时加入。**模型**标签的**本地**显示[本地模型](ai.md#本地模型)与其他模型运行程序。

应用仅在 Localhost 页或智能页打开时查找这些程序，最多每 10 秒一次，范围限于 127.0.0.1 与安装程序所用的文件夹。

haskone AI 下方列出本机安装的 AI 工具：Claude Code、Codex CLI、Gemini CLI、GitHub Copilot CLI、Qwen Code、OpenCode、Aider，以及 Claude 与 ChatGPT 桌面应用。工具通过 `PATH` 中的命令或 npm 及其安装程序使用的文件夹查找，应用不会运行这些工具。

单击一行可查看工具的开发者、版本（npm 包或安装程序提供时）与是否支持 haskone AI。Codex、Qwen Code、OpenCode 与 Aider 可在自身设置中填写与 OpenAI 兼容的地址，haskone AI 运行时，详情中有**复制 API 地址**；其余工具使用自己的账户。**设置文件夹**打开工具的设置文件夹，例如用户文件夹中的 `.codex`。

### 连接编程工具

haskone AI 运行时，**连接**可在确认后使 Claude Code、Codex CLI、OpenCode 或 Aider 使用 haskone AI。应用通过仅限本机的登录取得统一密钥，再把地址、密钥与模型 `auto`（由 haskone AI 按路由规则选择）写入工具自身的设置文件，保留文件中的其他内容：

| 工具 | 用户文件夹中的文件 | 写入的内容 |
| --- | --- | --- |
| Claude Code | `.claude\settings.json` | `env` 中的 `ANTHROPIC_BASE_URL`、`ANTHROPIC_AUTH_TOKEN` 与模型变量 |
| Codex CLI | `.codex\config.toml` | 使用 Responses API 的 `[model_providers.haskone]`，以及 `model_provider` 与 `model` |
| OpenCode | `.config\opencode\opencode.json` | `provider.haskone` 条目与 `model` |
| Aider | `.aider.conf.yml` | 带标记的区块，含 `openai-api-base`、`openai-api-key` 与 `model` |

haskone AI 同时提供 Anthropic API，因此 Claude Code 也可使用。连接后，该行显示**正在使用 haskone AI**。**断开连接**恢复被替换的值（保存在环境文件夹的 `data\ai-connections.json` 中），或移除写入的内容。已打开的工具重新启动后生效。

以下情况不更改设置文件：文件含有注释（JSONC）或无法解析；Aider 自身的文件已设置模型或 API 地址。Claude Pro、ChatGPT Plus 等订阅仅限原工具使用，只有 API 密钥可经 haskone AI 路由。

## llama.cpp（本地模型）

[llama.cpp](https://github.com/ggml-org/llama.cpp) 是开发环境运行本地模型的引擎。此项可选：haskone AI 的云端模型无需它即可使用，也可自行安装 Ollama 或 LM Studio，见[统一的模型地址](#统一的模型地址)。

在[智能页](ai.md)的**模型**标签中选择**本地**，单击**安装**，或运行 `haskone-dev install llamacpp`，官方的 Windows Vulkan 版本随即下载到环境文件夹的 `bin` 中，约 30 MB。它通过 Vulkan 驱动使用显卡（NVIDIA、AMD 或 Intel），没有可用的显卡时使用处理器。

开发环境以路由模式运行 `llama-server`，仅监听 127.0.0.1，默认端口为 31417。它列出全部模型，收到请求时载入相应模型，并停止最久未用的模型以腾出位置。模型为普通的 GGUF 文件，保存在环境文件夹的 `data\models` 中，不占用用户文件夹：

```toml
[llamacpp]
enabled = true   # false：保留安装但不运行
port = 31417
models_max = 1   # 同时载入的模型数量
models_dir = ''  # 自有 GGUF 文件所在的文件夹，一并列出
```

运行期间，智能页**模型**标签的[本地](ai.md#本地模型)以易读的名称（“Llama 3.2 1B Instruct”）与开发公司的图标列出模型，没有相应图标时使用 Hugging Face 的图标。在此可载入、卸载、搜索、下载与移除模型。名称中未注明量化时，仓库提供 Q4_K_M 则使用该版本。每次只进行一项下载，**取消**可停止下载。llama.cpp 自带的聊天页面位于 `http://127.0.0.1:31417`。

`models_dir` 指定已有 GGUF 文件的文件夹，每个模型占一个文件或文件夹。这些模型列为自有文件，haskone 不会移除。

模型下载完成后，以及两个服务器每次启动时，模型以自身名称登记到 haskone AI。连接到 haskone AI 的应用与编程工具因此可像使用云端模型一样请求 `bartowski/Llama-3.2-1B-Instruct-GGUF:Q4_K_M`。`haskone-dev ai-link` 手动执行相同的操作。移除的模型在 haskone AI 控制台中删除之前仍会列出，对它的请求改由其他模型处理。

各模型有各自的许可证，用于产品之前，在模型的 Hugging Face 页面确认。

## 统一的模型地址

同时安装 haskone AI 与 llama.cpp 时，两个服务器就绪后，开发环境把 llama.cpp 登记到 haskone AI。连接到 haskone AI（`http://127.0.0.1:31415/v1`）的应用与编程工具可按名称请求本地模型，也可请求云端模型。Localhost 页与智能页的概览把两者显示为一项，即 haskone AI：其 CPU 与内存包含 llama.cpp，llama.cpp 的故障也在此显示。

Ollama 与 LM Studio 使用各自的地址，运行时显示在智能页中。

haskone 不再运行 Portable AI Studio（2026-12-25 移除）。仍含 `[ai_studio]` 的设置文件可照常使用。`models_dir` 为空时，该文件夹中的对话模型继续列在**模型**标签的**本地**中。需要图像或语音功能时，可自行启动 Portable AI Studio。

`haskone-dev ai-link` 手动执行相同的操作，两者须在运行。重复执行不会产生变化；如需撤销，在 haskone AI 控制台中移除该提供商。

## Node 应用

`package.json` 中有 `dev` 或 `start` 脚本且不是 PHP 站点的项目，可随开发环境运行，在项目详情中选择**随服务器运行**。开发环境在项目文件夹中运行脚本（`npm run dev` 或 `npm start`），使用从 3100 起的单独端口，并设置 `PORT` 与 `BROWSER=none`。

网站服务器把 `name.localhost` 与 `name.test` 转发到该端口，包括 WebSocket，因此实时刷新可正常工作。Vite、Astro 与 Angular 忽略 `PORT`，因此为其添加 `--port` 与 `--host 127.0.0.1`。项目图标根据依赖项显示 Next.js、Nuxt、Astro 或 Vite。**不再运行**恢复为直接提供文件夹。更改在下次启动时生效。

命令行提供相同的操作，并可使用自定义命令：

```powershell
haskone-dev app shop on                          # 使用检测到的脚本与空闲端口
haskone-dev app shop on --command "npm run dev" --port 3200
haskone-dev app shop proxy 5173                  # 仅转发到自行启动的应用
haskone-dev app shop off
```

这些命令在 `haskone.toml` 的 `[sites.shop]` 中写入 `port` 与 `command`，命令中的 `{port}` 替换为端口。应用的 `PATH` 中优先使用开发环境自身的 Node.js（`haskone-dev install node`，来自 nodejs.org 的当前 LTS 版本），否则使用系统 `PATH` 中的版本。二者都没有时，问题标签提供安装 Node.js 的操作。

服务器列表以项目名称显示运行中的应用及其读数。停止开发环境时，应用及其启动的全部进程一并停止。

## 后台任务

后台任务是随开发环境运行的命令，例如队列处理或计划任务。每个 `[[workers]]` 条目包含以下设置：

| 设置 | 含义 |
| --- | --- |
| `name` | 字母、数字与连字符。日志为 `logs\worker-<名称>.log` |
| `command` | 命令行，写法与命令提示符相同 |
| `site` | 可选。在站点的文件夹中启动，并在 `PATH` 中优先使用该站点的 PHP |
| `cwd` | 可选的工作文件夹 |
| `env`、`env_file` | 可选的环境变量，直接写入（`env = { APP_ENV = "local" }`）或取自 `NAME=value` 格式的文件 |
| `enabled` | `false` 保留条目但不启动 |

设置 `site` 后，`php artisan …` 使用与站点相同的 PHP。用 `haskone-dev logs worker-<名称>` 查看日志。

后台任务与服务器同时启动，需要数据库的任务应重试直至数据库响应，Laravel 的队列处理即采用此方式。任务结束后与服务器一样重新启动，`status` 会列出它们。

## 环境文件夹的位置

环境文件夹保存服务器、站点、数据库与日志。应用与 `haskone-dev` 按以下顺序查找：

1. 命令行中的 `--root` 或环境变量 `HASKONE_DEV_ROOT`。
2. 程序旁含有开发环境的 `haskone` 文件夹，免安装版可借此随身携带。
3. 在应用中选择的文件夹，记录在应用数据文件夹的 `stack-root.txt` 中。
4. 应用数据文件夹中的 `dev` 文件夹，即可选择位置之前的版本使用的位置。

以上均不存在时，首次设置建议的位置依次为：免安装版旁的 `haskone`；有 D: 盘时的 `D:\haskone`；`C:\haskone`。如需改用其他位置，使用设置卡片中的**其他文件夹**，或配置标签中**服务器文件夹**的**更改**。

## 从 Laragon 或 XAMPP 迁移

`haskone-dev --root D:\dev import-laragon D:\laragon` 根据 Laragon 文件夹设置环境文件夹：

- **服务器**：直接运行 Laragon `bin` 文件夹中的 Apache 或 Nginx、PHP 与 MySQL 或 MariaDB，使用 Laragon 设置指定的版本，未指定时使用最新版本。配置、日志与证书使用环境文件夹自身的。
- **站点**：使用 Laragon 的站点文件夹（其设置中的 `DocumentRoot`，否则为 `www`），每个文件夹即一个站点。
- **设置**：沿用 Apache 或 Nginx 的选择、HTTPS 是否开启与各端口。
- **后台任务**：Laragon `usr\Procfile` 的每一行成为一个 `[[workers]]` 条目，`autorun` 行开启，其余关闭。
- **数据库**：从 Laragon 的数据文件夹复制到环境文件夹。先停止 Laragon 的数据库，导入不会复制运行中的数据库。

`--data skip` 改为使用空数据库。`--data use` 直接运行 Laragon 文件夹中的数据库，会更改其内容，仅应对 Laragon 文件夹的副本使用。除此之外，导入不会运行或更改 Laragon 文件夹中的任何内容。

端口与 Laragon 相同，因此运行 `haskone-dev start` 之前须停止 Laragon，或在 `haskone.toml` 中更改端口。Procfile 中使用 `$NAME` 的命令须改为 `%NAME%`，导入时会指出。

`haskone-dev --root D:\dev import-xampp C:\xampp` 以相同方式处理 XAMPP 文件夹：

- Apache、PHP 与 MariaDB 或 MySQL 直接运行，`htdocs` 作为站点文件夹。
- 端口取自 `apache\conf\httpd.conf`、`extra\httpd-ssl.conf` 与 `mysql\bin\my.ini`。
- `mysql\data` 中的数据库复制到环境文件夹，`--data` 的用法同上。
- 不读取 XAMPP 自身的 Apache 配置与虚拟主机。

导入前先停止 XAMPP 的服务器。Localhost 页的**使用 Laragon** 与**使用 XAMPP** 运行这些导入命令。

## 在编辑器中打开站点

**项目**标签中的每个项目都有打开按钮，在代码编辑器中打开项目文件夹。按钮对所有站点使用上次选择的编辑器，旁边的箭头列出找到的全部编辑器，也可打开项目文件夹或在浏览器中打开地址。没有找到编辑器时，按钮显示**获取 Studio**：下载 Studio，显示进度，并在其中打开项目；未安装 Studio 时，菜单中也提供同一项。

haskone 在安装程序使用的位置查找以下编辑器，并显示各自的图标：

- Studio、VS Code（含 Insiders）、Cursor、Windsurf、Google Antigravity、Kiro 与 Trae。
- VSCodium、Zed、PhpStorm、WebStorm、Sublime Text、Notepad++ 与 Windows Terminal。

在命令行中，`haskone-dev editors` 列出找到的编辑器，`haskone-dev open shop --in vscode` 在指定编辑器中打开 `shop` 站点；不写 `--in` 时使用找到的第一个。安装在其他位置或 haskone 未知的编辑器在 `haskone.toml` 中设置：

```toml
[editors.vscode]
exe = 'D:\Tools\VSCode\Code.exe'

[editors.fleet]
name = "Fleet"
exe = 'D:\Tools\Fleet\Fleet.exe'
```

## 在 Studio 中编辑站点

Studio 是 haskone 的可视化编辑器，在预览中显示运行中的站点。指向页面的某一部分并说明需求后，本机的 AI 编程智能体（Claude Code、Codex 等）更改站点的文件。它是 haskone 的一部分，在独立窗口中打开。为减小安装程序的体积，首次选择**获取 Studio** 时才下载（约 170 MB），无需另行安装；`haskone-dev install studio` 的作用相同。Studio 的首个版本尚未发布，在此之前下载会提示失败，并改为打开已安装的 [Gui](https://github.com/brijr/gui)，即 Studio 所基于的开源应用。

在 Localhost 页的打开菜单中选择 Studio，或运行 `haskone-dev studio shop`（原有的 `gui shop` 仍可用），`shop` 站点随即打开并显示运行中的页面，无需填写地址或启动命令。Studio 已打开时，站点在新标签页中打开。

开发环境未运行时，在后台启动，预览在站点响应后显示页面。关闭 Studio 后，开发环境继续运行，直到执行 `haskone-dev stop`，其输出写入 `logs/start.log`。

首次打开时，对话会询问是否允许智能体在该项目中工作，因为智能体会加载项目自身的设置，而这些设置可以运行命令。不作回答时站点仍会显示。

### 预览与主题

预览使用站点的 `.localhost` 地址，例如 `https://shop.localhost/`，因为只有 `localhost` 与 `*.localhost` 地址支持指向页面内容，`.test` 不支持。预览拒绝不受信任的证书，因此在运行 `haskone-dev trust` 之前使用 HTTP，之后使用 HTTPS。

`package.json` 中有 dev 脚本的站点（例如使用 Vite 的 Laravel）同样显示 PHP 站点。如需运行该脚本并预览其页面，在地址旁的菜单中选择 **Start Dev Server**。

Studio 使用本机已有的智能体，包括 VS Code 等编辑器扩展自带的 Claude Code 或 Codex。主题跟随 Windows，对话按钮旁的按钮在浅色与深色之间切换，**Settings → General → Theme** 可恢复为 **System**。

### 使用已安装的 Gui

Gui 不接受地址参数。`haskone-dev studio shop` 在其中打开文件夹，并显示两个值，在 Gui 中为该项目的启动命令填写一次：

- **启动命令**：`"<路径>\haskone-dev.exe" --root "<环境文件夹>" attach shop`。该命令按需在后台启动开发环境，全部服务器就绪后输出站点地址，然后等待。关闭预览或 Gui 时命令结束，开发环境继续运行。
- **地址**：站点的 `.localhost` 地址，同上。

haskone 优先使用自己的 Studio，否则使用默认位置的 Gui（`%LOCALAPPDATA%\Programs\Gui`）。程序位于其他位置时，在 `haskone.toml` 中设置：

```toml
[studio]
exe = 'D:\Apps\Gui\Gui.exe'
```

改名之前的文件使用小节名 `[gui]`，该名称仍然有效。

## HTTPS 证书

首次启动时，开发环境在 `ssl\ca` 创建自己的证书颁发机构，并在 `ssl\sites` 为每个站点签发证书。该颁发机构只能为[本地域名](#本地域名的-https)与 `.localhost` 名称作保证，不能用于任何 IP 地址，即使私钥泄露也无法用于真实网站。

### 信任颁发机构

在颁发机构受信任之前，浏览器会对证书发出警告。`haskone-dev trust` 将其加入当前用户的受信任根证书，Windows 会显示确认对话框，无需管理员权限。`haskone-dev untrust` 可将其移除。

Firefox 使用自己的证书库。如需使用 Windows 证书库，在 `about:config` 中把 `security.enterprise_roots.enabled` 设为 `true`。

### 证书有效期

颁发机构的有效期为 10 年。站点证书的有效期为 397 天，即浏览器接受的上限。到期前 30 天、站点名称变化或颁发机构更换时，启动时会重新签发。

## 常见问题

开发环境无法启动时，`start` 说明原因，并以编号列出可执行的操作。`haskone-dev diagnose` 可随时进行相同的检查，范围包括：

- 占用所需端口的程序，包括经 Windows 自带的 HTTP.sys 占用端口的 IIS。
- 占用数据文件夹的其他数据库服务器。
- 反复停止的服务器，附日志中说明原因的行与退出代码的含义。
- 证书是否受信任，以及 Firefox 是否设为忽略 Windows 证书库。

`haskone-dev diagnose --fix <编号>` 在确认后执行所列的操作，即结束占用端口的程序，或把开发环境改到空闲端口。停止 IIS 等 Windows 服务需要管理员权限，因此 `diagnose` 仅给出在管理员终端中运行的命令。

常见的提示与处理方法如下：

| 问题 | 处理方法 |
| --- | --- |
| “Port 80 is used by Skype (Skype.exe, PID …)” | 端口被其他程序占用。关闭该程序，或改用其他端口，`diagnose` 提供这两项操作 |
| “Port 80 is used by IIS (the W3SVC service, …) through HTTP.sys” | IIS 已开启。按 `diagnose` 的说明停止服务，或改用其他端口 |
| “The database's data folder … is in use by …” | 另一个 MySQL 或 MariaDB 正在使用该文件夹，例如 XAMPP 或 Laragon，先将其停止 |
| “Apache is not installed”或“… is not found” | 运行 `haskone-dev install apache`，或手动解压、设置 `home` |
| “… SHA-256 is …, the catalog expects …” | 下载的文件与目录不符，未解压。稍后或更换网络后重试 |
| “PHP 8.2, which a site in [sites] asks for, is not installed” | 运行 `haskone-dev install php 8.2`，或更改站点的 `php` |
| 服务器反复重启 | 查看 `start` 显示的日志或运行 `haskone-dev logs <名称>`，并为环境文件夹添加安全软件排除项 |
| “A DLL it needs is missing (0xC0000135)” | 安装最新的 Microsoft Visual C++ 可再发行组件包（x64） |
| 浏览器提示证书不受信任 | 运行 `haskone-dev trust`，然后重启浏览器 |
| `curl` 报告吊销检查错误 | Windows 的 TLS 库会检查吊销状态，本机颁发机构无法应答，可加 `--ssl-no-revoke` |
| `.test` 地址无法打开 | 运行 `haskone-dev hosts`，并确认没有 VPN 或代理接管这些地址 |
| 检查或启动时弹出安全软件的窗口 | 安全软件正在检查 `haskone-dev.exe`。选择允许，或为应用文件夹添加排除项 |

安全软件可能结束陌生的服务器，开发环境会重新启动它们。安全软件删除了服务器程序时，检查结果会注明。
