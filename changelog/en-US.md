# Changelog

[简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · **English** · [Español](es-ES.md) · [Deutsch](de-DE.md) · [日本語](ja-JP.md) · [한국어](ko-KR.md) · [Français](fr-FR.md) · [Русский](ru-RU.md) · [Türkçe](tr-TR.md) · [Português (Brasil)](pt-BR.md) · [עברית](he-IL.md) · [Українська](uk-UA.md) · [العربية](ar-SA.md)

User-visible changes in each haskone release. Versions follow [Semantic Versioning](https://semver.org/). This file is translated from the [Simplified Chinese changelog](zh-CN.md), entry for entry. haskone is based on Argus, whose changelog is in [argus/en-US.md](argus/en-US.md).

## 0.1.0 - 2026-12-25

The first haskone release: a fast task manager, a local web server and one place for your AI, in one app.

### Features

- **Localhost**: Run Apache or Nginx, PHP, and MariaDB or MySQL from one page, with databases, logs, and issues explained with a way to fix them.
- **Builds**: Create a build from a template or open a folder you already have. Each build can have its own local domain and HTTPS.
- **Intelligence**: See the AI programs that run, the services they are connected to, their sessions and the tokens used. “Pause all AI” stops the AI that haskone runs.
- **hask**: Chat with AI models in the app. Models can be filtered by free and paid, and other tools can use them all through one address.
- **Local AI**: Find, download and load models that run on this PC, and see whether they fit before you download.
- **System insights**: Let AI apps read about this PC's processes, performance, services and local server, without being able to change anything. Off by default.
- **haskone Studio**: Open a build with a coding agent and work in a separate window.
- **Task manager**: Processes, performance, history, services, startup items, the desktop monitor and the taskbar monitor.

### Known limitations

- **Code signing**: The program is not signed yet, so Windows SmartScreen may warn about an “unknown publisher” the first time it runs.
