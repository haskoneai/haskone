# Studio

Studio is haskone's visual editor for your sites. It shows a running site in a preview next to a chat with the AI coding agent you already use (Claude Code, Codex and others). Point at part of the page and say what you want, and the agent changes the site's files while the preview updates.

Studio is part of haskone and opens in a window of its own. It is haskone's build of the open-source app [Gui](https://github.com/brijr/gui) by Bridger Tower, without Gui's accounts, usage data and updates. The start screen greets you by the time of day.

## Getting Studio

There is one installer, haskone's. Studio is about 170 MB, so haskone downloads it only when you ask: choose **Get Studio** under **Open in…** on the Localhost page, or run `haskone-dev install studio`. The button shows the progress, and the build opens in Studio when it is done. Studio goes into your user's programs folder and needs no administrator rights.

Studio's first release is not out yet. Until then the download says that it failed, and haskone opens an installed Gui instead.

## Opening a Site

On the Localhost page, **Open in… → Studio** opens a site and shows it running straight away, with no address or start command to enter. `haskone-dev studio <site>` does the same from a terminal. If the stack is not running, it is started in the background. Details, including HTTPS in the preview and sites with a dev server, are in [Editing a site in Studio](../guide/dev-stack.md#editing-a-site-in-studio).

## Visual and Code

A project opens in the **Visual** view: the running site, where you point at what to change. **Code**, next to it in the toolbar, shows the project's files instead: a folder tree, and the file you pick in the same editor VS Code uses, with highlighting, **Save** (Ctrl+S) and the agent's edits showing as they land. **Open in VS Code** opens the project at that file in VS Code, or in Cursor, Antigravity, Windsurf or VSCodium, whichever you have; the arrow beside it picks another. The Studio reads and saves only files inside the open project.

## The Chat

The chat sits on the right of the window. **View → Move Chat to Other Side** puts it on the left, and **Settings → General → Chat position** also offers a floating chat.

## Starting a Project

**New project** on the start screen offers starters: Website, Dashboard, **brijr/ui**, and Blank (and Mobile app on a Mac). The brijr/ui starter is a React app whose screens are built from the [brijr/ui](https://ui.bridger.to) parts; its first start adds the parts (it needs the internet once, for about a minute), and it tells your agent how to add more.

## Voice

Voice mode (a comment said at a part of the page) and the transcripts of narrated recordings work on Windows too. The first time, the Studio downloads a speech model (about 70 MB). What you say is turned into text on this computer and is not sent anywhere for that.

## Agents

The Studio finds the coding agents installed on this computer, including the Claude Code or Codex inside the extension of VS Code and similar editors. The first time, the chat asks whether your agent may work in the project, because an agent loads the project's own settings, which can run commands.

**haskone AI** is listed among the agents too. It runs Claude Code's program with the models of haskone AI instead of a Claude account, so any model haskone AI routes can edit your site. The models that can answer now are listed by name, with **Auto** first.

## Privacy

What you write in the chat, and the files the agent reads for it, go to the provider of the model that answers. Studio keeps its own settings in `%APPDATA%\haskone Studio`.

## License

The Studio is licensed under Apache-2.0, as Gui is. It carries Gui's license and notice files, and a list of the changes made to it.
