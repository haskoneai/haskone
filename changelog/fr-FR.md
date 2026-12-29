# Journal des modifications

[简体中文](zh-CN.md) · [繁體中文](zh-TW.md) · [English](en-US.md) · [Español](es-ES.md) · [Deutsch](de-DE.md) · [日本語](ja-JP.md) · [한국어](ko-KR.md) · **Français** · [Русский](ru-RU.md) · [Türkçe](tr-TR.md) · [Português (Brasil)](pt-BR.md) · [עברית](he-IL.md) · [Українська](uk-UA.md) · [العربية](ar-SA.md)

Modifications visibles par les utilisateurs dans chaque version de haskone. Les numéros de version suivent la [gestion sémantique de version](https://semver.org/lang/fr/). Ce fichier est traduit du [journal des modifications en chinois simplifié](zh-CN.md), auquel il correspond entrée par entrée. haskone est basé sur Argus, dont le journal se trouve dans [argus/fr-FR.md](argus/fr-FR.md).

## 0.1.0 - 2026-12-25

Première version de haskone : un gestionnaire des tâches rapide, un serveur web local et un endroit unique pour l’IA, dans une seule application.

### Nouvelles fonctionnalités

- **Localhost**: Exécutez Apache ou Nginx, PHP et MariaDB ou MySQL depuis une seule page, avec les bases de données, les journaux et les problèmes expliqués et leur solution.
- **Projets**: Créez un projet à partir d’un modèle ou ouvrez un dossier existant. Chaque projet peut avoir son propre domaine local et HTTPS.
- **Intelligence**: Affiche les programmes d’IA en cours, les services auxquels ils sont connectés, leurs sessions et les jetons utilisés. « Suspendre toute l’IA » arrête l’IA exécutée par haskone.
- **hask**: Discutez avec des modèles d’IA dans l’application. Les modèles se filtrent entre gratuits et payants, et d’autres outils peuvent tous les utiliser par une seule adresse.
- **IA locale**: Trouvez, téléchargez et chargez des modèles qui s’exécutent sur ce PC, en sachant avant le téléchargement s’ils conviennent.
- **Infos PC**: Permet aux applications d’IA de lire les processus, les performances, les services et le serveur local de ce PC, sans rien pouvoir modifier. Désactivé par défaut.
- **haskone Studio**: Ouvrez un projet avec un agent de programmation et travaillez dans une fenêtre séparée.
- **Gestionnaire des tâches**: Processus, performances, historique, services, éléments de démarrage, moniteur de bureau et moniteur de barre des tâches.

### Limitations connues

- **Signature du code**: Le programme n’est pas encore signé : Windows SmartScreen peut signaler un « éditeur inconnu » au premier lancement.
