# Intelligence

The Intelligence page shows and controls the AI on this computer in one place: the AI programs that run, what your coding agents did and how many tokens they used, the models and keys you use, and the AI tools installed. It has six tabs: Overview, Models, Usage, Activity, Agents and System insights. The search box in the title bar filters the tab shown. Overview says first whether AI is on, off or paused. The chat, [hask](../hask/README.md), is a page of its own.

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../../docs/images/guide/intelligence-en-dark.png">
<img src="../../docs/images/guide/intelligence-en-light.png" alt="Intelligence page, Overview tab: the AI programs running, among them Claude Code, Codex CLI and haskone AI, each with a small live chart, and the CPU, GPU and memory curves of the one selected">
</picture>

## Overview

Overview is laid out like the [Resources](performance.md) page. On the left is a list: haskone AI first while it runs, then each other AI program that runs, and last **All AI**, their sum. Each has its CPU, memory and a small live chart. On the right are the moving CPU, GPU and memory charts of the one selected, and its figures. For all programs together these include the tokens your coding agents used and the requests haskone AI served in the last seven days; for one program its processes, how long it has run, its tokens when it is a coding agent haskone can read, the AI services it is connected to, and **Show in Processes**. Click a row, or use ↑ and ↓; Esc goes back to the first row.

The list knows coding agents (Claude Code, Codex CLI, Gemini CLI, GitHub Copilot CLI, Qwen Code, OpenCode, Aider, Goose), assistant apps (Claude, ChatGPT, Copilot, Perplexity), editors (Cursor, Windsurf, Antigravity) and model runners (haskone AI, which counts the local servers the stack runs behind it, such as llama.cpp, then Ollama, LM Studio, KoboldCpp, Jan). The figures include everything the program started, such as a build that an agent runs. The charts start when the page opens, and have a gap for the time it was closed; for earlier readings use [Timeline](history.md).

## Starting and Stopping haskone AI

**Start haskone AI** and **Stop haskone AI**, at the top right on every tab, start and stop haskone AI with its local models (llama.cpp) and [sharing on your network](#sharing-on-your-network). They run apart from the [local server](dev-stack.md): AI works while the web server is stopped, and stopping the web server leaves AI running. Both keep running when you close haskone. The buttons show once haskone AI or llama.cpp is installed; the [Welcome page](README.md) and the tray's quick panel and menu have them too.

**Copy API address**, on the Overview tab, copies `http://127.0.0.1:31415/v1`. Paste it into another program on this computer, such as an editor or a script, where it asks for an OpenAI address: the program then uses haskone AI's models. It also needs [the key for your apps](#keys).

To start haskone AI whenever the app opens, turn on **Start haskone AI with haskone** under **Settings → Intelligence**. If the local server started with haskone before the two were separate, this is on already.

When a start fails, for example because another program uses the port, Overview says so and the **Issues** tab on the Localhost page has the reason.

## Pausing All AI

**Pause all AI**, at the top right on every tab, stops haskone AI and its local models and turns off [System insights](#system-insights). Your web servers keep running, and so do programs you started yourself, such as Claude Code or Ollama; the page keeps listing them. Tools connected to haskone AI get no answer until you resume.

**Resume AI** turns back on what was on before: System insights stays off if it was off. The pause lasts across restarts of haskone and of haskone AI. The button shows once the local server is set up on the Localhost page.

A local server that was started by an older haskone version still runs haskone AI with it. Stop and start it once on the Localhost page, then start haskone AI here.

## hask

hask, the chat, talks to any model through haskone AI and has a page of its own in the navigation. How to use it, choose a model and what happens to your messages is described in [hask](../hask/README.md).

## Models

The models haskone AI can use, in the cloud and on this computer, by kind: chat, images, speech, transcription, embeddings and others. Each has the logo of the company that makes it, or of the provider when haskone does not know the maker. **Ready to use** lists those with a working key, and the switch at the end of a row takes a model out of the rotation. **Needs an API key** lists the rest, with **Add key**. Click a row for its limits, its size and its name for other programs.

**All**, **Cloud**, **Local**, **Free** and **Paid** choose which models show, by where they run or what they cost, with how many are ready. **Local** opens [the models on this computer](#local-models), and **Keys** [the keys](#keys) that reach the others. The list of models comes with haskone, and haskone AI keeps it up to date from the public lists of the providers you set up (see [Privacy](../../PRIVACY.md)). Many models are both free and paid: they have a free allowance, and the provider bills what goes beyond it if your account there can pay. The Cost column says **Free, then paid** for those. **Paid** also has the models of an address you added yourself, unless it is on this computer.

haskone knows this from the provider, not from your account: whether you are billed depends on your plan there. Set a spending limit on the provider's website if you add a key that can pay.

Models **On volunteers' computers** run through AI Horde on the computers of people who offer them. Whoever's computer answers can read your message, so keep private text away from them, or turn AI Horde off under Keys.

**Pick models by** sets which model answers when a program asks for the automatic one: balanced, the smartest, the fastest, the most reliable, or your own order (**Put first** in a model's details).

### Local Models

**Local** lists the models haskone AI runs on this computer. [llama.cpp](dev-stack.md#llamacpp-local-models) runs them; without it there is an **Install** button. The tiles show how many models are on this computer and what they take on the disk (those of other apps included), the model in memory, llama.cpp's memory, the graphics card's memory and the requests of the last seven days.

| Group | What it has |
| --- | --- |
| On Hugging Face | The results of your search, once you typed in the box and pressed Enter or **Search**: free GGUF models, the most downloaded first, with the size of the usual file (Q4_K_M). A whole name such as `bartowski/Llama-3.2-1B-Instruct-GGUF:Q4_K_M` is downloaded at once |
| On this computer | Your models, with **Load** and **Unload** to put one in memory or take it out. Click one to copy its name, open its page or remove it. **Chat**, at the top right, opens llama.cpp's own chat page |
| In other apps | The models that other apps keep on this computer (see below) |
| Suggested models | Known good models from small to large, for chat, coding, or text and images |
| Other model runners | Ollama, LM Studio, Jan, GPT4All and KoboldCpp: **Running**, with the address other programs can use when they answer on one, or **Installed**, with **Open** to start the app |

**Runs on** says before you download whether a model fits in your graphics card's memory (fast), needs the processor too (slower), or is too large for this computer.

To use GGUF files you already have, set their folder as `models_dir` (see [llama.cpp](dev-stack.md#llamacpp-local-models)).

### Models of Other Apps

haskone finds these apps where their installers put them, also when they are closed, and lists the models they downloaded:

| App | Where its models are looked for |
| --- | --- |
| Ollama | `.ollama\models` in your user folder, or the folder in `OLLAMA_MODELS` |
| LM Studio | `.lmstudio\models` or `.cache\lm-studio\models`, and the folder chosen in LM Studio's settings |
| Jan | `Jan\data` in `%APPDATA%` |
| GPT4All | `nomic.ai\GPT4All` in `%LOCALAPPDATA%` |
| Hugging Face's shared cache | `.cache\huggingface\hub`, or the folder in `HF_HUB_CACHE` or `HF_HOME`: GGUF files only |

Only names and sizes are read. haskone does not run, move or delete these models; use them in the app that keeps them. An app or a model folder that was moved somewhere else by hand is not found.

### Keys

Keys and the Usage tab are still in progress: they show when [Labs](settings/monitoring.md#labs) is on in Settings.

**Key for your apps** is the one key that programs on this computer use with haskone AI's address. It starts with the product's name, as in `sk-haskone-…`; one made by an earlier version keeps its old form until you make a new one. **New key** replaces it: the tools you connected here get the new one, any other program needs it from you.

Below are the providers whose key you added, with the requests of this month and whether the key works, and then those you can add. **Get a key** opens the provider's page. haskone AI keeps the keys encrypted on this computer, and haskone shows only their first and last characters.

Some providers need no key. They stay off until you turn them on, since your questions then go to them under their terms.

**Add your own**, under **Your own endpoints**, adds an account you already pay for: OpenAI, Anthropic, DeepSeek or xAI from the list, or **Other** for any address that answers like OpenAI's API. Enter the API key, and if you like a name and the models to use, separated by commas. Left empty, haskone AI asks the provider for its list and adds every chat model it offers.

The address must start with `https://`, so that the key is not sent unencrypted; only an address on this computer or your own network may use `http://`. The provider bills you for what you use, and its models show as **Paid** on the Models tab.

## Usage

Requests, tokens, how many succeeded, how long answers took and what the free tiers saved you against paid prices, for a day up to all time, with a chart and a table by app, provider and model. Only what goes through haskone AI is counted.

The [dashboard in the browser](#the-dashboard-in-the-browser) remains for what the app does not have yet: answers merged from several models, provider quotas, editing your own endpoints, client profiles, and limits or proxies per key.

## The Dashboard in the Browser

**Dashboard**, on the Overview and Agents tabs, opens haskone AI's own pages in the browser, signed in. The address in the browser names the page, such as `/dashboard`, `/models/keys` or `/routing/agents`; addresses you saved before still work. The pages have four parts:

- **Dashboard** greets you, says how many cloud, local, free and paid models are ready, has the address and key for your apps, shows whether you share haskone AI, and has the figures of what was asked.
- **Models** has the same choices as the app, the other kinds of models, and **Keys** as its last tab.
- **hask** is the chat, laid out as in the app: ways to start, and the model picker in the message box. Your chats are on the left, saved on this PC; the app's hask page shows the same ones. The settings, on the right, open with their button.
- **Routing** is who uses your AI: **Your network** for [sharing](#sharing-on-your-network) and **Agents** for the assistants and coding tools on this PC, hask first.

Point at a part to see its pages. On the right are search (`Ctrl` + `K`), whether you share haskone AI, the light and dark switch, and a menu that copies the address and key for your apps and opens the dashboard's settings.

## Sharing on Your Network

haskone AI can serve other devices on your network: family members' laptops, staff at a small business, or guests in their rooms. Each person or device gets a **sharing key** of its own. A key can have a limit of requests and tokens a day and an end date, and you can turn it off at any time. Your own key never leaves this PC: haskone checks the sharing key, then asks haskone AI with your key in its place.

### Sharing Your Apps

The builds you run on the [local server](dev-stack.md) can be shared the same way. The **Apps** tab of the [Routing](devices.md#apps) page lists them, each with a switch. A shared app shows on the page of everyone who has a sharing key, and opens at an address of its own, such as `http://192.168.1.20:31420`. Up to 20 apps can be shared at a time.

- A device gets in with its sharing key only. Its daily limits count for AI, not for apps. Turning a key off, or its end date, closes the apps to that device at once.
- The app never sees the key. It is asked by its own `.localhost` name, and links to its own addresses in its pages lead to the shared one.
- The first shared app makes Windows ask once more for administrator approval: the firewall rule then also covers ports 31420 to 31439, on private networks only.
- Hidden files and folders, such as `.env` and `.git`, are not served to other devices. phpMyAdmin cannot be shared.
- Everyone with a key can open every shared app, and pages travel unencrypted in your network. An app sees its visitors as coming from this computer, with their address in `X-Forwarded-For`, so turn off debug pages that trust local visitors.
- Live connections (WebSocket), such as the instant reload of a development server, do not work through a shared address.

Sharing apps needs haskone AI, which runs the sharing, and the local server, which serves the apps. While the local server is stopped, a shared app says that it does not answer; it works again when the server runs.

### Managing Sharing

Manage sharing on the app's [Routing](devices.md) page, or on the **Routing** page of the [dashboard](#the-dashboard-in-the-browser):

- **Share on this network** starts sharing. The first time, Windows asks for administrator approval to add a firewall rule that lets devices on **private** networks reach haskone on port 31416. Public networks stay closed. **Stop sharing** closes the port to the network again.
- **New key** makes a key with a name, an end date (or never) and optional daily limits. The key is shown once. In the app, a QR code signs a phone in. In the dashboard, **Copy for a guest** copies a short note with a link that signs the device in, and the address and key for their own apps.
- **Keys** lists every key with what it used today against its limits, its totals, when and from which addresses it was last used, and when it ends. A key can be turned off without deleting it.

On another device, opening the address from the Routing page shows a guest version of hask. It greets the guest by the time of day and says how many models there are to choose from and what is left of the key's requests and tokens today. The apps you share are at the top. The guest's chats are saved in the browser of that device only, up to 50 of them, separately for each key; the PC that shares does not keep them. Beside the chat are the saved chats, the choice of model, the key's usage and when it ends, and the address and key for OpenAI-compatible apps. The dashboard itself opens only on the PC that shares. Opening the same address on that PC goes to the full dashboard.

Daily counts start again at local midnight. Sharing works while haskone AI runs, with or without the local server, and stays on when haskone AI starts again. The keys and their usage stay in the stack's data folder.

## Activity

The tiles add up the connections, the sessions, their tokens and the requests. Click a column header in the table below them to sort, or a row for its details.

- **Connections to AI services.** Which programs are connected right now to a known AI service, and how many connections they have.
- **Agent sessions.** The Claude Code and Codex sessions of the last seven days: project folder, model, how long, tokens, and when they were last active. Click one for its answers and its tokens in, out and from cache.
- **Model usage.** Requests and tokens per model through haskone AI in the last seven days, as haskone AI counts them. Requests that a program sends straight to a provider are not counted.

### Tokens

The counts are the ones Claude Code and Codex write in their own session files, and include Claude Code's subagents. The Tokens column adds tokens in and tokens out.

| Figure | Meaning |
| --- | --- |
| Tokens in | Text the model read for the first time, including what it wrote to the provider's cache |
| Tokens out | Text the model wrote, its thinking included |
| From cache | Text read again from the provider's cache. A long session reads its whole conversation again with every answer, so this is by far the largest figure; providers charge much less for it |
| Answers | Replies of the model, the steps between tool calls included |

A session's figures cover all of it, also the part older than seven days; the tile counts the last seven days only. Session files can be hundreds of megabytes, so after haskone starts, the first count can take a few looks, ten seconds apart; until then a session shows "…". A session resumed as a copy may count the copied part twice. haskone shows no cost: prices depend on your plan and provider.

### How Activity Is Found

Everything is read on this computer with normal rights, and only while the page shows. Nothing is sent anywhere or written to disk.

| Shown | Read from |
| --- | --- |
| Running programs | The process list haskone already has: file name, folder and, for tools that npm installed, the package folder in the command line |
| Connections | The Connections page's list, matched with the addresses in Windows' own DNS cache. No lookup is made |
| Agent sessions | The session files in `.claude\projects` and `.codex\sessions` in your user folder. haskone picks out the time, the folder's name, the model's name and the token counts; prompts, answers and file contents in them are not kept or shown |
| Model usage | haskone AI's own statistics: counts only |

Limits: a program known under another file name is not recognized. A connection is missed when Windows no longer has the service's address in its cache, or when the program does its own lookups or uses a proxy or VPN; services that share an address can be mistaken for each other.

## Agents

The first row is [hask](../hask/README.md), the assistant that is built in and needs no setup. hask and the tools below it get their answers through haskone AI; when that is not installed, hask's row has **Install**. Below it are the AI coding tools and assistant apps installed on this computer, including Claude Code and Codex when only a code editor's extension brings them, with **Connect** for those that can use haskone AI. See [haskone AI (the AI router)](dev-stack.md#haskone-ai-the-ai-router).

## System insights

System insights gives the AI app you already use the facts about this computer. An AI app can see what runs on your PC now, but not what happened before. haskone records that, so with **Let your AI apps answer questions about this computer** on, you can ask your AI app questions such as:

- "Why was my PC slow at 3 pm?"
- "Which program has used the most memory this week?"
- "What starts with Windows, and what of it can I turn off?"
- "Why doesn't my shop project open?"
- "Which errors did PHP write in the last hour?"

The app answers from haskone's readings and history, and from the state, issues and logs of the local web server. It can only read them, not end a process, start a server or change a setting. System insights is off by default. For the setup and what can be read, see [System insights](settings/ai-access.md).
