# Product definition

What haskone is, who it is for, and the words used to describe it. The website, the README, the app's About page and the brand file follow this page: change it first, then the texts under [Where the words are](#where-the-words-are).

## In one sentence

haskone is a free, open-source home for your AI, apps and builds: one address for cloud and local AI models, a local server for your projects, sharing of both on your network, and a system monitor that shows what every program is doing. Windows comes first; Linux and macOS are planned ([multi-os.md](multi-os.md)).

- **Headline:** One home for / your AI, apps and builds (the tagline over two lines; chosen 2027-01-01). The other languages say projects, their word for builds
- **Tagline:** One home for your AI, apps and builds.
- **Lead:** One address for your cloud and local AI models. One local server for your projects. Share both with everyone on your network, each with a key of their own.

## Who it is for

| Reader | What they do today | What haskone gives them |
| --- | --- | --- |
| Web developer on Windows | Runs Laragon, XAMPP or a hand-made stack | The same sites and databases, with the reason shown when something does not start |
| Developer who codes with AI | Keeps keys and limits of several providers in several tools | One address for every tool, with the tokens and sessions in one list |
| Someone who wants AI to stay on the PC | Installs a separate program for local models | Local models downloaded and used inside the app |
| Windows power user | Opens Task Manager, then Resource Monitor | Fast lists, history, sensors, and which program holds a file or a port |

The first two readers come first when texts or features compete for room.

## The three parts

| Part | Promise | What backs it |
| --- | --- | --- |
| **Localhost** | Every build gets its own address | Apache or Nginx, PHP per build, MariaDB or MySQL, phpMyAdmin, Node builds, workers, local domains, HTTPS, issues with their cause, the import from Laragon |
| **Local AI** (the Intelligence page) | AI on your own computer | hask (the chat), local models through llama.cpp, tokens and agent sessions, System insights, Pause all AI; in Labs: free and paid online models, keys and haskone AI |
| **System monitor** | See what your computer is doing | Processes, Resources, Services, Startup, Connections, Timeline, tray and monitors, rules, sensors |

**Studio** and the editor list belong to Localhost: they open a build, they are not a fourth part. Since 2027-01-01 Studio is a feature of haskone, downloaded on request, not a product beside it. The only separate program is **hask Code**, the full code editor ([plan](studio-ide-plan.md)), which is not announced yet.

What joins the parts is the reason for one app: an issue on Localhost names the program that holds the port, and an AI client can read the PC's readings when System insights is on.

## Names

| Name | Meaning | Not |
| --- | --- | --- |
| Localhost | The page and the local server | "Dev stack" in texts for users |
| Intelligence | The page for everything about AI | "AI page" |
| Local AI | The AI part as a whole, in product texts (tagline, README, website) | "AI" alone, "AI router" |
| System monitor | The monitoring part as a whole, in product texts | "Task manager", which is Argus's word and Windows-only, and "PC monitor". "Task Manager" names only the Windows feature that replaces it |
| build | A folder the local server runs, with its own address (called project until 2026-12-25) | "Site" or "project" as the name of the tab or a row; "your projects" is fine in a sentence about someone's work. The other languages keep their everyday word for project, because a literal translation of build means compiled output |
| hask | The chat in the app | A support bot |
| Timeline | The page of recorded readings; the records themselves are still "history" | "History page" |
| haskone AI | The local address that passes requests to models | "Router", "gateway" |
| System insights | AI clients reading this PC, off by default | "AI access" |
| Studio | The visual editor inside haskone: it shows a site while an agent changes it | "Gui", "haskone Studio" (still the name of the program file and its folders) |
| hask Code | The full code editor, a program of its own (not released) | "haskone Code", "Studio" |

## Claims

Say only what the app does today:

- **Free and open source.** Every feature is included. Online models can cost money, billed by their providers.
- **No account and no telemetry.**
- **Private with a local model.** With an online model, the message goes to its provider. Never say that AI is always private.
- **System insights** is off by default and read-only.
- **Timeline** keeps 30 days by default.
- **Response times** come from the Argus project's measurements ([comparison](../start/comparison.md)); name the source.

Do not claim: a release date, availability on Linux or macOS, numbers of users, reviews, or that haskone is endorsed by Argus. Compare with other products by what haskone does, without claims about what they lack.

## Where the words are

| Text | File |
| --- | --- |
| Tagline and description | `brands/haskone/brand.json` |
| Home page, 11 languages | `website/src/locales/landing/<language>.json` |
| Page titles and search descriptions | `about` in `website/src/lib/site.ts` |
| Footer line | `website/src/components/site/Footer.tsx` and `website/src/locales/` |
| About page and setup guide, 14 languages | `about.tagline` in `locales/<language>/settings.json`, `locales/<language>/onboarding.json` |
| README and overview | `README.md`, `readme/README.zh-CN.md`, `docs/start/README.md` |

After changing the headline, draw the link previews again: `node website/scripts/social.mjs`.
