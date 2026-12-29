# Änderungsprotokoll

[简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [English](en-US.md) · [Español](es-ES.md) · **Deutsch** · [日本語](ja-JP.md) · [한국어](ko-KR.md) · [Français](fr-FR.md) · [Русский](ru-RU.md) · [Türkçe](tr-TR.md) · [Português (Brasil)](pt-BR.md) · [עברית](he-IL.md) · [Українська](uk-UA.md) · [العربية](ar-SA.md)

Für Benutzer sichtbare Änderungen der einzelnen haskone-Versionen. Die Versionsnummern folgen der [semantischen Versionierung](https://semver.org/lang/de/). Diese Datei ist eine Übersetzung des [vereinfachten chinesischen Änderungsprotokolls](zh-CN.md) und entspricht ihm Eintrag für Eintrag. haskone basiert auf Argus, dessen Änderungsprotokoll in [argus/de-DE.md](argus/de-DE.md) steht.

## 0.1.0 - 2026-12-25

Die erste Version von haskone: ein schneller Task-Manager, ein lokaler Webserver und ein zentraler Ort für KI in einer App.

### Neue Funktionen

- **Localhost**: Apache oder Nginx, PHP sowie MariaDB oder MySQL auf einer Seite ausführen, mit Datenbanken, Protokollen und Problemen samt Erklärung und Lösung.
- **Projekte**: Ein Projekt aus einer Vorlage erstellen oder einen vorhandenen Ordner öffnen. Jedes Projekt kann eine eigene lokale Domain und HTTPS haben.
- **Intelligenz**: Zeigt laufende KI-Programme, die Dienste, mit denen sie verbunden sind, ihre Sitzungen und verbrauchte Tokens. „Gesamte KI pausieren“ hält die KI an, die haskone ausführt.
- **hask**: In der App mit KI-Modellen chatten. Modelle lassen sich nach kostenlos und kostenpflichtig filtern, und andere Tools können alle über eine Adresse nutzen.
- **Lokale KI**: Modelle, die auf diesem PC laufen, suchen, herunterladen und laden – mit der Angabe vorab, ob sie passen.
- **PC-Einblicke**: KI-Apps können Prozesse, Leistung, Dienste und den lokalen Server dieses PCs lesen, ohne etwas ändern zu können. Standardmäßig aus.
- **haskone Studio**: Ein Projekt mit einem Programmieragenten öffnen und in einem eigenen Fenster arbeiten.
- **Task-Manager**: Prozesse, Leistung, Verlauf, Dienste, Autostart sowie Desktop- und Taskleistenanzeige.

### Bekannte Einschränkungen

- **Codesignatur**: Das Programm ist noch nicht signiert. Windows SmartScreen kann daher beim ersten Start vor einem „unbekannten Herausgeber“ warnen.
