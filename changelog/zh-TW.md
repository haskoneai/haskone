# 更新記錄

[简体中文](zh-CN.md) · **繁體中文** · [English](en-US.md) · [Español](es-ES.md) · [Deutsch](de-DE.md) · [日本語](ja-JP.md) · [한국어](ko-KR.md) · [Français](fr-FR.md) · [Русский](ru-RU.md) · [Türkçe](tr-TR.md) · [Português (Brasil)](pt-BR.md) · [עברית](he-IL.md) · [Українська](uk-UA.md) · [العربية](ar-SA.md)

haskone 各版本的使用者可見變更。版本編號遵循[語意化版本](https://semver.org/lang/zh-TW/)。本檔案譯自[簡體中文更新記錄](zh-CN.md)，與原文逐項對應。haskone 以 Argus 為基礎，其更新記錄見 [argus/zh-TW.md](argus/zh-TW.md)。

## 0.1.0 - 2026-12-25

haskone 的首個版本：快速的工作管理員、本機 Web 伺服器與統一管理 AI 的頁面，集於一個應用程式。

### 新功能

- **Localhost**：在一個頁面執行 Apache 或 Nginx、PHP、MariaDB 或 MySQL，檢視資料庫、記錄，以及問題的說明與修正建議。
- **專案**：用範本新增專案或開啟現有資料夾。每個專案可使用自己的本機網域與 HTTPS。
- **智慧**：顯示執行中的 AI 程式、已連線的服務、工作階段與權杖用量。「暫停所有 AI」可停止 haskone 執行的 AI。
- **hask**：在應用程式內與 AI 模型對話。模型可依免費與付費篩選，其他工具也能透過同一個位址使用這些模型。
- **本機 AI**：尋找、下載並載入在本機執行的模型，下載前說明本機能否執行。
- **電腦資訊**：讓 AI 應用程式以唯讀方式了解本機的處理程序、效能、服務與本機伺服器。預設關閉。
- **haskone Studio**：用程式設計代理程式開啟專案，在獨立視窗中工作。
- **工作管理員**：處理程序、效能、歷程記錄、服務、啟動項目、桌面監控與工作列監控。

### 已知限制

- **程式碼簽章**：程式尚未簽章，首次執行時 Windows SmartScreen 可能提示「未知的發行者」。
