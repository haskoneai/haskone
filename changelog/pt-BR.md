# Registro de alterações

[简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [English](en-US.md) · [Español](es-ES.md) · [Deutsch](de-DE.md) · [日本語](ja-JP.md) · [한국어](ko-KR.md) · [Français](fr-FR.md) · [Русский](ru-RU.md) · [Türkçe](tr-TR.md) · **Português (Brasil)** · [עברית](he-IL.md) · [Українська](uk-UA.md) · [العربية](ar-SA.md)

Alterações visíveis para o usuário em cada versão do haskone. As versões seguem o [Versionamento Semântico](https://semver.org/lang/pt-BR/). Este arquivo é traduzido do [registro de alterações em chinês simplificado](zh-CN.md), entrada por entrada. O haskone é baseado no Argus, cujo registro está em [argus/pt-BR.md](argus/pt-BR.md).

## 0.1.0 - 2026-12-25

A primeira versão do haskone: um gerenciador de tarefas rápido, um servidor web local e um só lugar para a IA, em um único aplicativo.

### Novos recursos

- **Localhost**: Execute Apache ou Nginx, PHP e MariaDB ou MySQL em uma só página, com bancos de dados, logs e problemas explicados com a solução.
- **Projetos**: Crie um projeto a partir de um modelo ou abra uma pasta existente. Cada projeto pode ter seu próprio domínio local e HTTPS.
- **Inteligência**: Mostra os programas de IA em execução, os serviços a que estão conectados, suas sessões e os tokens usados. “Pausar toda a IA” interrompe a IA que o haskone executa.
- **hask**: Converse com modelos de IA no aplicativo. Os modelos podem ser filtrados entre gratuitos e pagos, e outras ferramentas podem usar todos por um só endereço.
- **IA local**: Encontre, baixe e carregue modelos que rodam neste PC, sabendo antes do download se eles cabem.
- **Informações do PC**: Permite que aplicativos de IA leiam os processos, o desempenho, os serviços e o servidor local deste PC, sem poder alterar nada. Desativado por padrão.
- **haskone Studio**: Abra um projeto com um agente de programação e trabalhe em uma janela separada.
- **Gerenciador de tarefas**: Processos, desempenho, histórico, serviços, itens de inicialização e os monitores da área de trabalho e da barra de tarefas.

### Limitações conhecidas

- **Assinatura de código**: O programa ainda não é assinado; por isso, o Windows SmartScreen pode alertar sobre um “fornecedor desconhecido” na primeira execução.
