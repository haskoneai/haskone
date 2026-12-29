# Product definition

What haskone is, who it is for, and the words used to describe it. The website, the README, the app's About page and the brand file follow this page: change it first, then the texts under [Where the words are](#where-the-words-are).

## In one sentence

haskone is a free, open-source Windows app that runs your projects locally, reaches your AI models through one address, and shows what every program on your PC is doing.

- **Headline:** Code, AI and your PC in one app
- **Tagline:** Your PC, your local server and your AI tools, in one fast app.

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
| **Intelligence** | Any model, one address | hask (the chat), free and paid models, keys, local models through llama.cpp, tokens and agent sessions, PC insights, Pause all AI |
| **PC monitor** | See what your PC is doing | Processes, Performance, Services, Startup, Connections, Timeline, tray and monitors, rules, sensors |

**haskone Studio** and the editor list belong to Localhost: they open a build, they are not a fourth part.

What joins the parts is the reason for one app: an issue on Localhost names the program that holds the port, and an AI client can read the PC's readings when PC insights is on.

## Names

| Name | Meaning | Not |
| --- | --- | --- |
| Localhost | The page and the local server | "Dev stack" in texts for users |
| Intelligence | The page for everything about AI | "AI page" |
| build | A folder the local server runs, with its own address (called project until 2026-12-25) | "Site" or "project" as the name of the tab or a row; "your projects" is fine in a sentence about someone's work. The other languages keep their everyday word for project, because a literal translation of build means compiled output |
| hask | The chat in the app | A support bot |
| Timeline | The page of recorded readings; the records themselves are still "history" | "History page" |
| haskone AI | The local address that passes requests to models | "Router", "gateway" |
| PC insights | AI clients reading this PC, off by default | "AI access" |
| haskone Studio | The editor that shows a site while an agent changes it | "Gui" |

## Claims

Say only what the app does today:

- **Free and open source.** Every feature is included. Online models can cost money, billed by their providers.
- **No account and no telemetry.**
- **Private with a local model.** With an online model, the message goes to its provider. Never say that AI is always private.
- **PC insights** is off by default and read-only.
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
