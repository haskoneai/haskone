# 官网与发行镜像

本页说明官网 `hask.one` 与发行镜像的组成、页面内容、构建与部署，以及面向搜索引擎和语言模型的输出、邮件与软件源清单。

## 站点组成

`hask.one` 由四个 Workers Static Assets 服务组成。站点使用 Free 套餐，只发布静态文件和重定向规则；区域上另有一条按 `Accept` 改写路径的规则，见[搜索引擎与语言模型](#搜索引擎与语言模型)。

服务配置在 [`website/`](../../website/)，构建产物位于 `target/official-web/dist/`。各域名提供的内容：

| 域名 | 内容 |
| --- | --- |
| `hask.one` | 十一语言首页、下载、更新日志、政策、中英文稳定版与开发版文档、文档搜索、`/llms.txt` 和 `/.well-known/security.txt` |
| `www.hask.one` | 永久跳转到主域名的相同路径 |
| `dl.hask.one` | 按版本提供安装包、免安装版、`SHA256SUMS.txt` 和各语言的更新内容文件 `release-notes.<语言>.json` |
| `update.hask.one` | `latest.json`、`beta.json` 及 0.9.0 起的 `latest-v2.json`、`beta-v2.json`，缓存时间为两分钟 |

主域名的首页含常见问题，`/llms.txt` 供语言模型读取。早先的 `/questions/` 地址永久跳转到首页的常见问题。

### 首页

各语言的首页均为 [`views/Landing.tsx`](../../website/src/views/Landing.tsx)，依次为应用截图（每页一个标签）、助手的动态形象、功能、用途、平台与常见问题。截图在各语言中均显示英文版应用。

文字位于 `src/locales/landing/<语言>.json`，以英文为源，名称取自当前品牌，由测试比对各语言与英文文件。样式位于 `styles/landing.css`。动态形象（`components/landing/Avatar.tsx`）即应用的标志：设置 `intro` 属性时，先播放与应用相同的开场动画（柱条升起，连成字母 h，再变为面孔）。颜色随访客所在时段变化，取自品牌中可选的 `dawnTop` 至 `nightFoot` 颜色，未设置时使用白天的颜色。它仅在显示时活动，访客要求减少动态效果时保持静止。

页头包含搜索、下载按钮、语言与主题。GitHub 链接与星标数位于页脚。

标题下方的窗口默认显示应用截图。如需改为使用虚构读数的可操作演示，在 `website/public-settings.json` 中设置 `"hero": "live"`；设为 `"screenshots"` 则恢复截图。开发服务器在刷新页面后生效，公开站点在下次构建后生效。演示位于 `src/components/landing/HeroLive.tsx`，读数位于 `live-data.ts`。应用界面变化时，与截图一并更新。

2026-12-25 之前带交互演示的首页（`views/Home.tsx`）已从源代码中移除，仍可在 Git 的提交 `2f31eb08` 中找到。副本位于 Git 之外的 `archives.local/2026-12-25/website-before-new-home/`。

应用外观变化后，按以下命令更新截图：

```sh
node scripts/ui-steps.mjs --language en-US website-home
node website/scripts/home-shots.mjs
```

### 隐私政策页

此页由 `PRIVACY.md` 生成，译文按内容块保存：简体中文位于 `src/locales/privacy/zh.json`，其他语言位于 `src/locales/<语言>.json`。`PRIVACY.md` 的内容块变化后，构建与测试会停止，直到各语言均有译文。2026-12-25 的译文未经法律审核。

首次部署前，须确认 `brands/<名称>/brand.json` 中 `contactEmail` 的地址能够收信，因为 `security.txt` 与安全报告页会列出该地址。同一文件的 `repository` 为空时，网站不显示指向议题、源文件与发行版的链接。

### 颜色与字体

全站颜色在 `styles/tokens.css` 中由品牌 `logoColors`（`brands/<名称>/brand.json`）的三种颜色混合而成，由 `lib/layout.tsx` 写入 `<html>`。更改品牌标志的颜色后，包括文档在内的全站颜色随之改变。

`styles/look.css` 定义宣传页面的外框：平面页头、圆角按钮与 Bricolage Grotesque 字体。该字体没有西里尔字母、中文、日文与韩文字形，这些语言使用系统字体。

页头的主题控件是一个按钮（`components/site/HeaderTools.tsx` 的 `ThemeButton`），每次单击在浅色与深色间切换。首次单击前跟随系统；切回与系统一致的外观后，重新跟随系统。

## 页面内容

各部分内容的来源如下：

| 内容 | 来源 |
| --- | --- |
| `/docs/`（英文）、`/zh/docs/`（中文） | 稳定版标签；标签中没有英文页面时，`/docs/` 回退到开发版提交。上游 Argus 标签的文档布局见下文 |
| `/docs/dev/`、`/zh/docs/dev/`、下载页的系统要求、链接预览图 | 部署时读取的同一 `main` 提交 |
| 首页数据 | 见[采样说明](../../website/src/data/README.md) |
| 首页、下载页和更新日志页的版本说明 | 稳定版标签中各语言的 `changelog/<语言标签>.md` |
| 提交统计 | 开发版提交 |
| GitHub 星标、复刻与下载次数 | 构建时读取 GitHub API；星标与复刻数在页面加载后由浏览器更新 |

首页顶部的**查看更新内容**链接到当前语言的**更新日志**页，定位到首页显示的版本。首页下方保留近期版本的摘要。

稳定版标签早于 `changelog/` 目录时，版本说明读取根目录的中英文两份。稳定版标签缺少某种语言时，取 `main` 提交中该语言已发布版本的条目。

本地预览每小时最多读取一次 GitHub API，读取失败时沿用上次结果；没有结果时，首页不显示星标、复刻与下载次数。

页面加载后，浏览器直接向 GitHub API 读取当前的星标与复刻数（不附带 Cookie 与来源页面地址），更新页脚与首页的数字并存入本地存储；距上次读取不到一分钟的页面不再重复读取。无法访问 GitHub 或超出匿名请求限额时，页面保留构建时或上次读到的数字中较新的一份。页面的 CSP 为此允许连接 `https://api.github.com`，[隐私政策](../../PRIVACY.md)中有相应说明。

### 文档

文档使用 Fumadocs，提供中文与英文两套。搜索索引只包含文档，在 Web Worker 中下载与搜索。中英文的稳定版与开发版分别导出精简索引：`docs-search/` 下的 `stable.json`、`dev.json`、`en-stable.json` 与 `en-dev.json`。

文档页加载完成后，在浏览器空闲时预先下载当前语言与版本的索引，首次搜索无需等待；其他页面在打开搜索框时才下载。索引允许过期后先用旧副本再后台更新（`stale-while-revalidate`），格式不符时绕过缓存重新下载。

搜索按所选版本进行；清除版本筛选时同时搜索两版，两版各占一半结果名额，正在阅读的版本在前。文档侧栏顶部可切换到另一版本的同一篇。官网与文档共用跟随系统、浅色和深色的主题偏好。

文档引用的图片在构建时随页面复制，由 Fumadocs 与页面一同打包，带尺寸并按内容命名。按主题提供的截图（`<picture>`）显示为与站点当前主题相同的一张；页面的 Markdown 副本只保留浅色的一张，链接到 GitHub 上的原文件。

### 多语言

官网支持 11 种语言，语言菜单按以下顺序排列（`src/lib/languages.ts`）：英文、简体中文、繁体中文、西班牙文、德文、日文、韩文、法文、俄文、土耳其文和乌克兰文。详细文档提供英文（`/docs/`）与简体中文（`/zh/docs/`）：简体中文与繁体中文页面的文档入口指向中文文档，其余语言指向英文文档。各语言页面的特性与系统要求取自英文 README，两种中文页面取自中文 README。

每种语言有独立网址，英文不带前缀。官网不按浏览器语言自动跳转：根地址仅对选择过其他语言的访客转到该语言首页；页面语言与访客的语言不同时，在页头下方提示对应版本。

更新日志正文使用各语言自己的译文。缺少译文时，繁体中文页面回退为简体中文，其余语言回退为英文，并在正文前说明。日期与页面控件按所选语言显示。

## 构建与部署

英文页面取自 `docs/`，中文取自 `docs-zh/`。上游 Argus 的标签中文在 `docs/`、英文在 `docs-en/`，`website/scripts/content.mjs` 的 `sourceDir` 按标签判断读取位置。

本地开发运行仓库根目录的 `start-website.bat`，默认地址为 `http://localhost:4321`。开发服务器将工作区的 `docs/` 与 `docs-zh/` 分别映射到 `/docs/dev/` 与 `/zh/docs/dev/`，保存后可在浏览器查看；`/docs/` 与 `/zh/docs/` 保留稳定版文档。

依次运行 `start-website.bat build` 和 `start-website.bat preview`，可预览完整的静态站点。目录分工、本地预览和浏览器检查命令见 [website/README.md](../../website/README.md)。

### 构建

在具有完整发行标签的检出目录执行以下命令：

```powershell
pnpm install --frozen-lockfile
pnpm site:build
pnpm site:check
```

Next.js 以经校验的发行数据静态导出下载页和版本信息，构建脚本再为每个页面写入只允许其内联脚本哈希的内容安全策略。

### 发行镜像

构建按公开 SHA-256 核对两种 EXE，并用客户端的公钥校验安装包及签名发布说明；清单带有 [ML-DSA 签名](release.md#后量子签名)时一并校验。当前通道的文件优先由镜像提供；超过 25 MiB 的单个文件及历史版本，链接回相同版本的 GitHub 发行文件。Free 额度变化时，同步核对 [Cloudflare 限制](https://developers.cloudflare.com/workers/platform/limits/)。

构建产物 `release.json` 保留稳定版与测试版通道的下载元数据。本地静态校验与部署后的 `downloads` 公网校验，均检查两个通道引用的安装包和免安装版，包括大小、SHA-256 与大文件的上游重定向；两个通道指向同一版本时只检查一次。

测试版文件缺失或损坏会使下载镜像阶段失败，后续更新清单与官网部署随之停止。

### 部署

各服务的配置由 `website/scripts/workers.mjs` 按 `brand.json` 中的名称与 `homepage` 生成，写入 `target/official-web/cloudflare/`。`deploy.mjs` 会自动执行这一步。

依次部署 `downloads`、`updates`、`site`、`www`，每一步使用 `node website/scripts/verify.mjs <服务>` 从公网验证结果，再继续下一步；官网页面须与本次构建逐字节一致。

部署前可先试运行：

```powershell
node website/scripts/workers.mjs
pnpm dlx wrangler@4.156.2 deploy --dry-run --config target/official-web/cloudflare/site.json
```

正式部署使用相同命令，去掉 `--dry-run`。

撤回发布后，从最新正式发布重新运行构建与部署，并视需要在 Cloudflare 清除被撤回的缓存文件。

### 部署工作流

工作流通过 `website/scripts/deploy.mjs` 调用固定版本的 Wrangler。对 429、部分 5xx 网关错误及明确的连接超时，最多尝试三次，间隔 5 秒、15 秒。认证、权限与配置错误立即终止；部署成功后，仍逐阶段进行公网校验。

GitHub Actions 使用 Secret `CLOUDFLARE_API_TOKEN` 和变量 `CLOUDFLARE_ACCOUNT_ID`。部署令牌对四个 `haskone-*` Worker 使用 `Individual Workers Editor`，对 `hask.one` 使用 `Workers Routes Write`。

`ARGUS_WEBSITE_DEPLOY=true` 时，GitHub Release 发布完成后调用 [`website.yml`](../../.github/workflows/website.yml)；也可从 Actions 对 `main` 手动部署。工作流只从 `main` 或版本标签发布，来源不符或缺少令牌、账户 ID 时，在构建前终止。

## 搜索引擎与语言模型

页面的标题、描述、规范地址、语言互链和结构化数据在构建时生成。结构化数据按页面声明：

- 首页声明网站、发布者（名称与标志）、应用及常见问题
- 下载页声明应用
- 文档页声明文章与面包屑

开发版中稳定版也有的页面，以稳定版为规范地址；只在开发版中的页面，以自身为规范地址。站点地图只列出规范地址，并以发布日期或文档最后提交日期标注更新时间。

聊天软件与社交网络为链接显示的图片是 `website/src/images/social/social-<语言>.jpg`（1200 × 630）。更改品牌、标题或首页图片后，用 `node website/scripts/social.mjs` 重新生成。

文档的描述取正文第一段，截至 150 字以内的最后一个完整句子。

### 供工具读取的文件

`/llms.txt` 按 [llms.txt](https://llmstxt.org/) 的格式汇总首页的介绍、与任务管理器的差异、常见问题和英文稳定版各文档的 Markdown 地址，并在末尾列出中文文档入口。内容取自首页与文档的数据，随构建更新。`/llms-full.txt` 是英文稳定版文档全文。

中英文各文档的 Markdown 副本（`/llms.mdx/zh/docs/…/content.md` 与 `/llms.mdx/docs/…/content.md`）供工具读取，响应头 `X-Robots-Tag: noindex` 使副本不出现在搜索结果中。

`robots.txt` 允许抓取全部页面，仅排除 Next.js 的导航数据文件和下文的 `index.md`。它按 [Content Signals](https://contentsignals.org/) 声明 `ai-train=yes, search=yes, ai-input=yes`：内容可用于搜索、AI 回答和 AI 训练，与提供 `/llms.txt` 的用意一致。

### Markdown 协商

请求头 `Accept` 含 `text/markdown` 时，页面的地址返回该页的 Markdown。

Cloudflare 的 Markdown for Agents 仅限 Pro 及以上套餐；Worker 的 `run_worker_first` 在 Free 额度用尽后对匹配的请求返回 429，会使整站不可用。因此，构建时由 `website/scripts/markdown.mjs` 在每个页面旁写入 `index.md`：

- 文档沿用 `/llms.mdx/` 下的副本。
- 其他页面转换 `<main>` 的内容，跳过控件、隐藏元素和带 `data-markdown="skip"` 的交互演示。
- 开头的 YAML 写明标题、描述和地址。

`_headers` 为页面和副本加上 `Vary: Accept`。请求由区域上的一条 URL 重写规则转到 `index.md`，创建方法见[创建 URL 重写规则](#创建-url-重写规则)。

不带结尾斜杠的地址先由静态资源服务跳转到带斜杠的地址，再按该规则改写。部署后的 `site` 校验以 `/en/download/` 检查协商结果；规则缺失时只输出警告，不中止部署。

新增页面时同样会生成副本，含交互演示的区块加 `data-markdown="skip"`。

### 创建 URL 重写规则

> [!IMPORTANT]
> 该规则不随部署发布，须在官网部署出 `index.md` 之后创建一次。先于部署创建时，Markdown 请求会得到 404。

在 Cloudflare 控制台的 `hask.one` 区域中，按以下步骤创建 URL Rewrite Rule：

1. 依次选择 **Rules → Overview**，再选择 **Create rule → URL Rewrite Rule**。
2. 匹配方式选择 **Custom filter expression**，在 **Edit expression** 中填入以下表达式。表达式限定主域名，避免改写同一区域下 `dl`、`update` 与 `www` 的请求。

   ```text
   http.host eq "hask.one" and any(http.request.headers["accept"][*] contains "text/markdown") and ends_with(http.request.uri.path, "/")
   ```

3. **Path** 选择 **Rewrite to → Dynamic**，填入以下表达式；**Query** 保持不变。

   ```text
   concat(http.request.uri.path, "index.md")
   ```

## 邮件与分发清单

`contact@hask.one` 接收一般联系，`security@hask.one` 接收私密漏洞报告。两个地址通过 Cloudflare Email Routing 转发至已验证的收件箱，目的地址在 Cloudflare 中管理。

`website/public-settings.json` 中的 `emailRoutingVerified` 控制各语言页脚、安全报告页和 `security.txt` 的邮件入口。`security.txt` 的有效期在构建时刷新。

构建同时复用 `scripts/lib/packages.mjs` 在 `target/official-web/dist/packages/` 生成 WinGet（1.28.0，默认 `en-US` 并附 `zh-CN`）和 Scoop 清单草案。清单使用版本化的上游 URL 与对应文件的 SHA-256。WinGet 清单可用 `node scripts/packages.mjs validate <清单目录>` 核对，自动提交配置见[发布到 WinGet](release.md#发布到-winget)。软件源审核合并并验证安装后，再公布相应安装命令。
