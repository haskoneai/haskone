# Registro de cambios

[简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [English](en-US.md) · **Español** · [Deutsch](de-DE.md) · [日本語](ja-JP.md) · [한국어](ko-KR.md) · [Français](fr-FR.md) · [Русский](ru-RU.md) · [Türkçe](tr-TR.md) · [Português (Brasil)](pt-BR.md) · [עברית](he-IL.md) · [Українська](uk-UA.md) · [العربية](ar-SA.md)

Cambios visibles para el usuario en cada versión de haskone. La numeración sigue el [versionado semántico](https://semver.org/lang/es/). Este archivo es una traducción del [registro de cambios en chino simplificado](zh-CN.md), con correspondencia entrada por entrada. haskone se basa en Argus, cuyo registro de cambios está en [argus/es-ES.md](argus/es-ES.md).

## 0.1.0 - 2026-12-25

Primera versión de haskone: un administrador de tareas rápido, un servidor web local y un único lugar para la IA, en una sola aplicación.

### Nuevas funciones

- **Localhost**: Ejecute Apache o Nginx, PHP y MariaDB o MySQL desde una sola página, con las bases de datos, los registros y los problemas explicados junto con su solución.
- **Proyectos**: Cree un proyecto a partir de una plantilla o abra una carpeta existente. Cada proyecto puede tener su propio dominio local y HTTPS.
- **Inteligencia**: Muestra los programas de IA en ejecución, los servicios a los que están conectados, sus sesiones y los tokens usados. «Pausar toda la IA» detiene la IA que ejecuta haskone.
- **hask**: Converse con modelos de IA en la aplicación. Los modelos se pueden filtrar por gratuitos y de pago, y otras herramientas pueden usarlos todos con una sola dirección.
- **IA local**: Busque, descargue y cargue modelos que se ejecutan en este PC, y compruebe si caben antes de descargarlos.
- **Información del PC**: Permite que las aplicaciones de IA lean los procesos, el rendimiento, los servicios y el servidor local de este PC, sin poder cambiar nada. Desactivado de forma predeterminada.
- **haskone Studio**: Abra un proyecto con un agente de programación y trabaje en una ventana aparte.
- **Administrador de tareas**: Procesos, rendimiento, historial, servicios, elementos de inicio y los monitores del escritorio y de la barra de tareas.

### Limitaciones conocidas

- **Firma de código**: El programa aún no está firmado, por lo que Windows SmartScreen puede avisar de un «editor desconocido» la primera vez que se ejecuta.
