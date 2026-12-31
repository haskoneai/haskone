<div align="center">

<img src="../brands/haskone/logo.svg" width="112" height="112" alt="haskone 标志">

# haskone

**AI、应用与代码，同在一处**

<!-- languages:start · node scripts/lang-bar.mjs -->
<p align="center">
  <a href="../README.md"><picture><source media="(prefers-color-scheme: dark)" srcset="../docs/images/languages/en-inactive-dark.svg"><img src="../docs/images/languages/en-inactive-light.svg" alt="English" height="32"></picture></a>
  <a href="#haskone"><picture><source media="(prefers-color-scheme: dark)" srcset="../docs/images/languages/zh-CN-active-dark.svg"><img src="../docs/images/languages/zh-CN-active-light.svg" alt="简体中文" height="32"></picture></a>
</p>
<!-- languages:end -->

[![许可证](https://img.shields.io/badge/license-AGPL--3.0--or--later-A42E2B?logo=gnu&logoColor=white)](../LICENSE)
[![平台](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011%20(x64%20%C2%B7%20ARM64)-0078D4)](#-系统要求)
[![官网](https://img.shields.io/badge/website-hask.one-6d6bff)](https://hask.one)

<!-- sponsors:start · node scripts/sponsors.mjs -->
<!-- sponsors:end -->

[AI 与路由](#-ai-与路由) · [本地服务器](#-本地服务器) · [系统监控](#-系统监控) · [下载](#-下载) · [文档](#-文档) · [构建](#-从源码构建)

</div>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../docs/images/guide/localhost-dark.png">
  <img src="../docs/images/guide/localhost-light.png" alt="Localhost 页：服务器正在运行，上方卡片显示服务器、CPU、内存、今日请求、问题、项目、数据库与磁盘空间，下方列出 PHP、MariaDB 与 Apache 及其日志">
</picture>

<br>

haskone 把云端与本地的 AI 模型集中到同一个地址，在本地服务器上运行你的项目，并可将两者共享给网络中的其他人，每人使用各自的密钥。haskone 免费且开源。

本地服务器的理念与 Laragon 相近：在一个文件夹中运行 Apache 或 Nginx、PHP 与 MariaDB 或 MySQL，每个项目都有自己的 `.test` 或 `.localhost` 地址，并经 HTTPS 访问。服务器自动下载并校验，每个项目可使用各自的 PHP 版本，一键即可在编辑器中打开项目。

haskone 还内置了 hask 与快速的系统监控：hask 可与你的任一模型对话，包括在本机运行的模型；系统监控涵盖进程、性能历史、服务、文件占用与网络连接。无需另装应用即可了解项目与电脑的运行情况。

产品、指南与动态见 [hask.one](https://hask.one)。haskone 核心的系统监控来自一个开源项目，详见[致谢](#-致谢)。

## 🧠 AI 与路由

<table>
<tr>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="../docs/images/guide/hask-dark.png"><img src="../docs/images/guide/hask-light.png" alt="hask 页，尚未提问：hask 的面孔、四种开头，以及带有模型选择的消息框"></picture></td>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="../docs/images/guide/intelligence-dark.png"><img src="../docs/images/guide/intelligence-light.png" alt="智能页：左侧列出本机正在运行的 AI 程序，右侧为 haskone AI 的 CPU、GPU 与内存曲线"></picture></td>
</tr>
</table>

**haskone AI** 让所有模型共用一个地址：既有添加了密钥的云端服务商，也有经 llama.cpp 在本机运行的模型。你的应用与编程智能体只需使用这一个地址，由 haskone AI 选择模型，也可自行指定。详见 [AI 说明](../docs-zh/guide/ai.md)。

- **hask**：独立的对话页，可使用上述任一模型。
- **智能**：本机 AI 程序的 CPU、GPU 与内存占用，编程智能体的会话与 token 用量，以及你的模型与服务商密钥。
- **在网络中共享**：身边的人和设备可使用你的 AI 与你运行的应用，各用各的密钥，并可设置每日限额与截止日期。手机扫描二维码即可登录；你自己的密钥不会离开本机。
- **单独启动**：haskone AI 与本地服务器各有启动和停止按钮，在各自的页面与“欢迎”页上均可操作。**暂停全部 AI** 一次停止 haskone 的 AI 及其本地模型。
- **系统信息**：默认关闭；开启后，本机的 AI 客户端可只读查询进程、性能与历史。

共享在[“路由”页](../docs-zh/guide/devices.md)管理，该页还列出网络中的设备。此页仍在开发中：在设置中打开 **实验功能** 即可试用，也可使用浏览器中 haskone AI 控制台的同名页面。

## 🧰 本地服务器

**Localhost** 页用于配置和运行开发环境：服务器与版本、项目、数据库、本地域名、HTTPS、问题与日志。同一环境也可通过命令行 `haskone-dev` 运行：

```powershell
haskone-dev --root D:\dev init    # 创建环境文件夹与带注释的 haskone.toml
haskone-dev --root D:\dev install php     # 下载并校验服务器（另有 apache、nginx、mariadb）
haskone-dev --root D:\dev start   # 启动网站服务器、PHP 与数据库；按 Ctrl+C 停止
haskone-dev --root D:\dev sites   # 列出各站点的地址（在另一个窗口中运行）
haskone-dev --root D:\dev stop
```

不指定 `--root` 时，环境文件夹取环境变量 `HASKONE_DEV_ROOT`，未设置则为应用数据文件夹中的 `dev` 文件夹。

- **站点**：`www` 下的每个文件夹即一个站点，地址为 `https://<名称>.localhost`；文件夹中有 `public` 或 `web` 时以其为站点根目录。`<名称>.test` 地址需修改一次 hosts 文件，修改时会请求管理员批准。
- **HTTPS**：本机生成的证书颁发机构仅限 `.test` 与 `.localhost`，为每个站点签发证书；`haskone-dev trust` 将其加入当前用户的受信任根证书。
- **服务器**：可在 Localhost 页或用 `haskone-dev install` 从发布方下载 Apache、Nginx、PHP 与 MariaDB，并核对固定的 SHA-256；也可使用已有的 Laragon 或 XAMPP 文件夹。每个站点可使用各自的 PHP 版本，队列等后台任务随环境一同运行。
- **从 Laragon 迁移**：`haskone-dev import-laragon D:\laragon` 接管 Laragon 的服务器、站点、设置与 Procfile 后台任务，并复制其数据库，不改动 Laragon 文件夹。
- **配合 haskone Studio**：站点的 **打开方式** 按钮或 `haskone-dev studio <站点>` 会在 [haskone Studio](https://hask.one/docs/studio/) 中打开站点，你自己的 AI 编程智能体可直接修改你所指的页面。

安装、端口与问题排查见[开发环境说明](../docs-zh/guide/dev-stack.md)。

## ✨ 系统监控

<table>
<tr>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="../docs/images/features/processes-zh-CN-dark.svg"><img src="../docs/images/features/processes-zh-CN-light.svg" width="390" alt="进程页从应用视图切换到进程树，再搜索 code，只剩 Visual Studio Code 及其子进程"></picture><br><b>进程</b>：按应用、进程树或列表浏览，可搜索、排序与结束整个进程树。可多选进程一并结束或调整优先级，可指定 CPU 核心，查看句柄、模块与线程，并提示疑似资源泄漏。</td>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="../docs/images/features/performance-zh-CN-dark.svg"><img src="../docs/images/features/performance-zh-CN-light.svg" width="390" alt="资源页显示 CPU 利用率、速度、温度与功耗，每个性能核与能效核各有一条曲线"></picture><br><b>资源</b>：逐核 CPU 负载、频率、温度与功耗，网络吞吐，以及内存、磁盘（SMART）与 GPU 详情</td>
</tr>
<tr>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="../docs/images/features/history-zh-CN-dark.svg"><img src="../docs/images/features/history-zh-CN-light.svg" width="390" alt="在时间线页的时间范围列表中选择 3 天，再依次单击曲线上的两个时段，下方列出各时段占用最高的进程"></picture><br><b>历史</b>：选择时间范围，单击曲线上任意时刻即可查看当时占用最高的进程</td>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="../docs/images/features/files-zh-CN-dark.svg"><img src="../docs/images/features/files-zh-CN-light.svg" width="390" alt="把一个表格文件拖到窗口上，对话框列出正在使用它的 Excel 与 Windows 资源管理器，并结束其中一个"></picture><br><b>文件占用</b>：把文件或文件夹拖到窗口上，即可列出正在使用它的进程</td>
</tr>
<tr>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="../docs/images/features/rules-zh-CN-dark.svg"><img src="../docs/images/features/rules-zh-CN-light.svg" width="390" alt="右键单击 HandBrake，把优先级设为低，再开启效率模式"></picture><br><b>右键菜单</b>：设置优先级、开启效率模式，或添加每次启动时都生效的规则</td>
<td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="../docs/images/features/ports-zh-CN-dark.svg"><img src="../docs/images/features/ports-zh-CN-light.svg" width="390" alt="在连接页搜索 8080，找到监听该端口的进程与连接到它的进程，并关闭该连接"></picture><br><b>连接与端口</b>：按端口查找连接及其进程，并可关闭连接</td>
</tr>
<tr>
<td colspan="2" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset="../docs/images/features/ai-zh-CN-dark.svg"><img src="../docs/images/features/ai-zh-CN-light.svg" width="806" alt="AI 客户端询问昨天下午电脑为何变慢，经 MCP 调用两个工具后作答；旁边的时间线页标出 15:05–15:20 并列出该时段占用最高的进程"></picture><br><b>系统信息</b>：本机的 AI 客户端可经 MCP 读取进程、性能、历史、服务与启动项，只读且默认关闭（<a href="../docs-zh/guide/settings/ai-access.md">说明</a>）</td>
</tr>
</table>

<table>
<tr>
<td width="50%" valign="top"><b>服务与启动项</b><br>启动、停止与删除服务，修改启动类型；启用、禁用或删除启动项。启动项包含非系统计划任务，并可按“位置”列筛选。</td>
<td width="50%" valign="top"><b>托盘与监视器</b><br>托盘图标实时显示 CPU 占用，桌面与任务栏监视器常驻显示读数；<kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Esc</kbd> 随时显示或隐藏窗口</td>
</tr>
<tr>
<td width="50%" valign="top"><b>替换任务管理器</b><br>可<a href="../docs-zh/architecture/task-manager.md">替换 Windows 任务管理器</a>，按 <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Esc</kbd> 打开；可运行新任务与重启 Windows 资源管理器，运行新任务提供五种运行身份。</td>
<td width="50%" valign="top"><b>外观与主题</b><br>云母背景，跟随系统强调色与深浅主题，也可使用自己的主题文件；14 种界面语言，默认英文</td>
</tr>
<tr>
<td width="50%" valign="top"><b>本地开发环境</b><br>在一个文件夹中运行 Apache 或 Nginx、PHP 与 MariaDB 或 MySQL，<code>www</code> 下每个文件夹即一个站点，由本机证书颁发机构提供 HTTPS（<a href="../docs-zh/guide/dev-stack.md">说明</a>）</td>
<td width="50%" valign="top"><b>权限与隐私</b><br>标准权限即可查看全部进程；特权服务与管理员运行可按需开启。不含使用遥测与自动崩溃上报（<a href="../PRIVACY.md">隐私策略</a>）</td>
</tr>
</table>

<sub>以上为系统监控的示意动画。</sub>

## ⚡ 与系统任务管理器对比

| | haskone | Windows 任务管理器 |
| --- | --- | --- |
| 切换页面与排序 | 28–52 毫秒 | 127–871 毫秒 |
| 冷启动 | 739 毫秒 | 2970 毫秒 |
| 资源占用历史 | 默认保留 30 天，可查看任意时刻占用最高的进程 | 性能曲线仅显示最近 60 秒 |
| 硬件读数 | CPU 温度（需开启内核传感器）与功耗、磁盘健康与 SMART 属性 | 无 CPU 温度与磁盘健康 |
| 排查问题 | 文件占用、网络连接与端口、资源泄漏提示 | 无；网络连接与文件句柄需借助资源监视器 |

以上为上游项目在空闲电脑上测得的中位数，从单击鼠标（冷启动从启动程序起）计至窗口显示完整的目标画面。完整对比与测试条件见[与系统任务管理器对比](../docs-zh/start/comparison.md)。

## 📦 下载

可从 [hask.one](https://hask.one) 或本仓库的[发布页](https://github.com/haskoneai/haskoneai/releases)下载安装版或免安装版。首个版本发布前，请[从源码构建](#-从源码构建)。

安装版与免安装版的区别、下载校验与更新方法见[安装与更新](../docs-zh/start/install.md)。

## 💻 系统要求

- **操作系统**：Windows 10 22H2（内部版本 19045）及以上版本（含 Windows 11），支持 x64 与 ARM64 架构
- **图形**：支持 DirectX 11 的图形设备与驱动

已验证的系统版本、功能差异与权限要求详见[兼容范围](../docs-zh/guide/hardware-data.md#系统兼容范围)。

## 🔑 快捷键

| 操作 | 按键 |
| --- | --- |
| 切换页面 | <kbd>Ctrl</kbd>+<kbd>1</kbd> … <kbd>Ctrl</kbd>+<kbd>9</kbd> |
| 下一个 / 上一个页面 | <kbd>Ctrl</kbd>+<kbd>Tab</kbd> / <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Tab</kbd> |
| 搜索当前页面 | <kbd>Ctrl</kbd>+<kbd>F</kbd> |
| 临时暂停刷新 | 按住 <kbd>Ctrl</kbd>，松开后恢复（进程页、资源页） |
| 打开详细信息 | <kbd>Enter</kbd> |
| 结束进程 | <kbd>Alt</kbd>+<kbd>E</kbd> 或 <kbd>Delete</kbd>（<kbd>Shift</kbd>+<kbd>Delete</kbd> 跳过确认） |
| 显示或隐藏窗口（全局） | <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>Esc</kbd> |

完整按键列表可在“设置 → 快捷键 → 查看快捷键”中查看，更多操作说明请参阅[使用指南](../docs-zh/guide/README.md)。

## 📚 文档

文档以英文（`docs/`）编写，并翻译为中文（`docs-zh/`）。

| 文档 | 内容概览 |
| --- | --- |
| [入门](../docs-zh/start/quick-start.md) | 快速入门、安装与更新、与系统任务管理器的对比 |
| [使用指南](../docs-zh/guide/README.md) | 界面与操作、后台常驻与快捷键、设置说明、开发环境、硬件数据的来源与限制 |
| [开发指南](../docs-zh/development/README.md) | 开发环境与命令、构建与缓存机制、性能基线与测量方法 |
| [架构](../docs-zh/architecture/README.md) | 系统分层与数据流、技术栈选型、各模块职责 |
| [设计](../docs-zh/design/README.md) | 设计原则、曲线动画实现、窗口外观与材质 |
| [已知问题](../docs-zh/known-issues.md) | 当前版本的已知限制 |
| [更新日志](../changelog/zh-CN.md) | 历次版本的变更 |

## 🔧 从源码构建

构建前需准备以下环境：

- Rust `stable-x86_64-pc-windows-msvc` 或 `stable-aarch64-pc-windows-msvc` 工具链（1.100.0 及以上）
- Node.js 26.15.0 及以上的 26.x 版本（亦支持 24.24.0 及以上的 24.x LTS）与 pnpm 12.29.0
- Visual Studio Build Tools（勾选“使用 C++ 的桌面开发”工作负载）

在仓库根目录下使用 PowerShell 运行：

```powershell
.\start.bat           # 开发模式：Rust 与资源文件修改后自动编译并重启，编译失败时保留当前实例
.\start.bat build     # 发布构建：生成 target\release\argus.exe，安装后名为 haskone.exe
cargo build -p haskone-cli --release   # 开发环境命令：target\release\haskone-dev.exe
```

代码检查、打包安装程序与清理缓存等更多命令，请参阅[开发指南](../docs-zh/development/README.md)。

## 🤝 参与贡献

欢迎提交问题与拉取请求，参与前请先阅读[贡献指南](../.github/contributing/CONTRIBUTING.zh-CN.md)。安全漏洞请按[安全策略](../.github/SECURITY.md)私下报告。

## 🧭 路线图

已发布的变化见[更新日志](../changelog/zh-CN.md)，后续计划见[路线图](../docs-zh/roadmap.md)。当前工作包括以下几项。

- [ ] **首个正式版本**：签名更新、安装程序与官网
- [ ] **Linux 与 macOS**：先支持开发环境，再支持系统监控

<a id="code-signing-policy"></a>

## 🔐 代码签名策略（Code signing policy）

haskone 的发布文件尚未进行代码签名。启用签名后，本节将写明签名服务、批准每次签名的人员与签名范围：本仓库源码经 GitHub Actions 构建的主程序、辅助程序、卸载程序与安装程序；随附的第三方程序保留其原有签名。

- **隐私策略（Privacy policy）**：[English](../PRIVACY.md)（中文译本随首个版本提供）。

应用内更新使用独立的 Minisign 发布密钥校验安装包与版本号；Windows Authenticode 用于验证可执行文件的签名者。

## 🙏 致谢

haskone 派生自 [@Ray-lea](https://github.com/Ray-lea) 及其贡献者开发的 Windows 任务管理器 [Argus](https://github.com/Ray-lea/Argus)，并基于以下开源项目，在此诚挚致谢：

| 项目 | 用途 |
| --- | --- |
| [Argus](https://github.com/Ray-lea/Argus) | 任务管理器：采集层、界面、特权服务与安装程序 |
| [GPUI Kit](https://gpui-kit.com/) | 原生桌面组件、窗口、表格与图表 |
| [windows-rs](https://github.com/microsoft/windows-rs) | Windows 原生接口的 Rust 绑定 |
| [rcgen](https://github.com/rustls/rcgen) | 开发环境的本机证书颁发机构与站点证书 |
| [Biome](https://biomejs.dev/)、[NSIS](https://nsis.sourceforge.io/) | 开发检查与 Windows 打包 |
| [serde](https://serde.rs/)、[reqwest](https://github.com/seanmonstar/reqwest) 等 Rust 库 | 序列化、网络等基础功能 |
| [PawnIO](https://pawnio.eu/)、[PawnIO.Modules](https://github.com/namazso/PawnIO.Modules) | 可选内核传感器所用的签名驱动与采集模块 |
| [ZenStates-Core](https://github.com/irusanov/ZenStates-Core)、[LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor)、[GNR-SMU](https://github.com/Kyworn/gnr-smu) | AMD SMU 表等 CPU 寄存器布局参考 |
| [Intel IGCL](https://github.com/intel/drivers.gpu.control-library)、[AMD ADL](https://github.com/GPUOpen-LibrariesAndSDKs/display-library) | GPU 遥测接口 |

全部第三方组件及其许可声明见 [THIRD-PARTY-NOTICES.txt](../THIRD-PARTY-NOTICES.txt)。本仓库的历史从 haskone 首个公开版本开始，Argus 的历史见[其仓库](https://github.com/Ray-lea/Argus)。

<!-- supporters:start · node scripts/supporters.mjs -->
<!-- supporters:end -->

## 📄 许可证

haskone 是自由软件，以 [GNU Affero 通用公共许可证](../LICENSE)第 3 版或（由用户选择）任何更新版本（`AGPL-3.0-or-later`）发布。

<div align="center">
<br>
<sub>haskone · AI 与路由、本地服务器与系统监控 · © 2026 haskone 贡献者 · 基于 Argus，© 2026 Argus 贡献者</sub>
</div>
