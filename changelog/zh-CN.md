# 更新日志

**简体中文** · [繁體中文](zh-TW.md) · [English](en-US.md) · [Español](es-ES.md) · [Deutsch](de-DE.md) · [日本語](ja-JP.md) · [한국어](ko-KR.md) · [Français](fr-FR.md) · [Русский](ru-RU.md) · [Türkçe](tr-TR.md) · [Português (Brasil)](pt-BR.md) · [עברית](he-IL.md) · [Українська](uk-UA.md) · [العربية](ar-SA.md)

haskone 各版本的用户可见变更。版本号遵循[语义化版本](https://semver.org/lang/zh-CN/)；`pnpm release` 根据提交信息生成草稿，其他语言的版本由本文件逐条翻译而来。haskone 基于 Argus，其更新日志见 [argus/zh-CN.md](argus/zh-CN.md)。

## 0.1.0 - 2026-12-25

haskone 的首个版本：快速的任务管理器、本地 Web 服务器与统一管理 AI 的页面，集于一个应用。

### 新功能

- **Localhost**：在一个页面运行 Apache 或 Nginx、PHP、MariaDB 或 MySQL，查看数据库、日志，以及对问题的解释与修复建议。
- **项目**：用模板新建项目或打开已有文件夹。每个项目可使用自己的本地域名与 HTTPS。
- **智能**：显示正在运行的 AI 程序、已连接的服务、会话与令牌用量。“暂停所有 AI”可停止 haskone 运行的 AI。
- **hask**：在应用内与 AI 模型对话。模型可按免费与付费筛选，其他工具也能通过同一个地址使用这些模型。
- **本地 AI**：查找、下载并加载在本机运行的模型，下载前说明本机能否运行。
- **系统信息**：让 AI 应用以只读方式了解本机的进程、性能、服务与本地服务器。默认关闭。
- **haskone Studio**：用编程智能体打开项目，在独立窗口中工作。
- **任务管理器**：进程、性能、历史、服务、启动项、桌面监控与任务栏监控。

### 已知限制

- **代码签名**：程序尚未签名，首次运行时 Windows SmartScreen 可能提示“未知发布者”。
