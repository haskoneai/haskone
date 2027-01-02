# Dev Stack

This page describes the local development stack: Apache or Nginx, PHP and MariaDB or MySQL run from one folder, with a site per folder and HTTPS. It covers setting the stack up, server versions, the settings file, sites and addresses, workers, moving from Laragon, certificates, and common problems.

The stack is run with the `haskone-dev` command, or from the **Localhost** page in the window (see [The Localhost Page](#the-localhost-page)).

## The Localhost Page

<picture>
<source media="(prefers-color-scheme: dark)" srcset="../../docs/images/guide/localhost-en-dark.png">
<img src="../../docs/images/guide/localhost-en-light.png" alt="Localhost page, Overview tab: the server running with its address and up time, cards for servers, CPU, memory, requests today, issues, builds, databases and disk space, and the PHP, MariaDB and Apache servers with their versions, ports, CPU and memory">
</picture>

The page shows the stack's state, its servers, their versions and its sites, and any problems that would stop it from running. It has five tabs: Overview, Builds, Issues (with a dot when something was found), Software and Config (AI has a [page of its own](ai.md)). The search box in the title bar filters the tab shown. Software is described under [Server Versions](#server-versions). It uses `haskone-dev.exe` from the app's folder for everything that changes the stack. Without it the page can show the stack but cannot start it or check it for problems, and it says so. Start stays grey.

- At the top right of every tab: the stack's state, and the **Start Localhost**, **Stop Localhost**, **Open in browser**, **Server folder** and **Logs** buttons.
- Before the first setup, Overview has a card that shows the folder the stack will use (see [Where the Stack Lives](#where-the-stack-lives)) with **Set up**, **Other folder…**, and **Use Laragon** or **Use XAMPP** for each such folder found in `C:\` or `D:\`. **Set up** creates the folder and installs the newest Apache, PHP and MariaDB in the background; Issues and Software show each install. **Use Laragon** and **Use XAMPP** ask first, then reuse that folder's servers and sites and copy its databases (see [Moving from Laragon or XAMPP](#moving-from-laragon-or-xampp)).
- **Start Localhost** sets up the stack folder if needed and starts the stack in the background. The servers keep running after the window closes. **Stop Localhost** stops the stack, the database last with a clean shutdown.
- **Server folder** opens the stack folder. The builds folder has its own button on the Builds tab.
- **Logs** opens the log panel under the issues, from any tab. It lists what the servers wrote, newest first and in one list by time: requests, errors, PHP warnings and the database's notes.
  - Choose a server at the top of the panel to see only its log. With a server selected on the Overview, **Logs** opens at that one. **Errors and warnings** leaves out the rest. The title bar's search filters the log too.
  - Click an entry to read all of it, a stack trace included, and to copy it.
  - Passwords, keys and the parameters of web addresses are left out, and your user folder is written as `%USERPROFILE%`. **Open logs folder** leads to the files as the servers wrote them.
- **Overview** starts with the server's state in words, with its address and up time while it runs, and eight tiles:

  | Tile | Shows |
  | --- | --- |
  | Servers | How many run, of how many |
  | CPU, Memory | All servers together, with a curve of the last minute and the peak. They add up each server's process and the processes it started, from the same readings as the Processes page; the curves start when the page opens |
  | Requests today | What your builds served since midnight, by the hour, and how many requests failed (status 400 and up). Counted from the web server's access log, without the landing page's own requests |
  | Issues | How many the check found; click it for the Issues tab |
  | Builds | How many there are and the domain they open at; click it for the Builds tab |
  | Databases | The size of the database server's files |
  | Disk space | What the stack folder takes, without your builds. Both sizes are read again every five minutes |

  In a window tall and wide enough, two panels follow: **Requests today**, a bar for each hour with the failed requests marked, and **Memory by server**, the five servers that take the most.

- **Issues** lists what `diagnose` finds. The check runs when the page opens, after each start or stop, and on **Check again**. There is nothing to check until the stack folder is set up. An action the app can carry out has a **Do it** button. The app asks before it acts. Ending a program is marked as a dangerous action. A server that is not installed has an **Install** button for the newest version haskone knows, which installs it as the Software tab does. When the stack's certificate authority is not trusted yet, **Do it** trusts it for your user; Windows asks you to confirm.
- The table below them lists the servers, the [apps you share](ai.md#sharing-your-apps) on your network with their addresses, and tools such as phpMyAdmin. All your builds are on the Builds tab. Click a column header to sort: figures from the highest first, again for the lowest, a third time for the usual order. Click a row, or use ↑ and ↓, for its details beside the table, or below it in a narrow window; Esc closes them. The Builds tab works the same way.
- **Servers** shows each server by its program's name and logo, with its state, version, port, CPU and memory, or why it failed. In a wide window, **Last minute** has a curve of its CPU. Its details add a larger one, the process ID, how long it has been up, its restart count and **Show in Processes**. haskone AI is one row, with the server of its local models included. PHP's worker processes (`php-1`, `php-2`…, or `php-8.3-1`… for a version a site asked for) share one row, with how many there are, their ports and their figures added up.
- **Builds** starts with five tiles: builds, today's requests, issues, the local domain and the databases' size. **Start Localhost** or **Stop Localhost**, **New build** and **Open builds folder** are at the top right, beside the tabs. **New build** opens a name box: type a name of lowercase letters, digits and hyphens and press **Create** or Enter, and the build's folder appears in the builds folder with a starter `index.php`, served at once at `http://<name>.localhost/` (the same as `haskone-dev new <name>`). It never replaces a folder that is already there. Each folder in the builds folder is a row: the logo of the framework it uses (Laravel, WordPress and others, recognised from its files), its name, its address and a button that opens it. Its details have its folder, a drop-down for its PHP version (or **Run with server** for a Node app), and **Open in…** for a code editor.
- **Config** has the local domain and changes the web server's HTTP and HTTPS ports, the database's port, the server folder (not while the stack runs; the old folder stays as it is) and the sites folder, and has two switches: **Start the server with haskone** starts the stack whenever the app opens, unless it already runs, and **Start when signing in to Windows** is the app's own setting from **Settings → Startup and tray**. The first of the two is also under **Settings → Localhost**. haskone AI has [a switch of its own](ai.md#starting-and-stopping-haskone-ai). The port drop-downs offer the usual ports; a port set by hand in `haskone.toml` shows as one more choice. A port another server of the stack uses is refused. A running stack takes a new port or folder at its next start.

The tray icon's quick panel has a **Local server** row with the stack's state and a **Start** or **Stop** button; a click on the row opens the Localhost page. With the tray menu chosen instead of the panel, the menu has a **Local server** submenu that does the same. Both appear only when `haskone-dev.exe` is beside the app.

The installer puts `haskone-dev.exe` beside the app. The portable download is the app alone; for the Localhost page there, put `haskone-dev.exe` in the same folder.

The page uses the stack folder in the app's data folder, or the folder in the `HASKONE_DEV_ROOT` environment variable when it is set.

## Setting Up

The stack downloads the servers it needs, or runs builds you already have, such as those in a Laragon or XAMPP folder.

### Creating the Stack Folder

Build the command with `cargo build -p haskone-cli --release` (it is `target\release\haskone-dev.exe`), then create a stack folder:

```powershell
haskone-dev --root D:\dev init
```

Without `--root`, the stack folder is the one in the `HASKONE_DEV_ROOT` environment variable, else `%LOCALAPPDATA%\dev.haskone.app\dev`. `init` creates these folders and a commented `haskone.toml`:

```text
D:\dev\
  haskone.toml            ports, PHP worker count, where each server is installed
  bin\<server>\<version>\  installed servers; the newest version is used
  downloads\               the downloaded archives, kept for reinstalling
  www\                     the sites; http://localhost lists them on a landing page
  etc\  data\  logs\  run\  ssl\  tmp\   written by the stack
```

### Adding the Servers

Each server is found in one of three ways:

- **From the catalog.** `haskone-dev install apache`, `install php` and `install mariadb` download the newest version haskone knows, check it, and unpack it into the stack folder (see [Server Versions](#server-versions)). `install phpmyadmin` and `install composer` add the [tools](#phpmyadmin-and-composer). `haskone-dev setup` installs all five that are missing.
- **Unpacked by hand.** Unpack the official ZIP builds into `bin\apache\<version>\`, `bin\nginx\<version>\`, `bin\php\<version>\` and `bin\database\<version>\` (MariaDB or MySQL). The newest version folder is used.
- **Elsewhere.** Set `home` in the server's section of `haskone.toml` to an existing install, for example `D:\laragon\bin\apache\httpd-2.4.66-win64-VS17`. Such folders are only read and run: configuration, data and logs always go to the stack folder.

PHP runs as `php-cgi.exe`, which both the non-thread-safe (NTS) and thread-safe builds include; the catalog installs NTS builds. The same PHP version can run in Laragon or XAMPP at the same time: haskone's PHP keeps an opcode cache of its own.

### Starting and Stopping

| Command | What it does |
| --- | --- |
| `start` | Checks the installs and ports, writes the servers' configuration, creates the database on first start, starts everything and lists the sites. It stays in the foreground: Ctrl+C stops the stack |
| `stop` | Stops a running stack from another window: the web server first, the database last with a clean shutdown |
| `start ai`, `stop ai` | Starts or stops haskone AI, which runs apart from the web servers. See [AI](ai.md) |
| `status` | Each server's state, process ID, port and restart count |
| `logs [name]` | The end of a server's log (`apache`, `nginx`, `php-1`, `database`, …); without a name, the list of logs |
| `sites` | The sites, their addresses, and what still needs doing |
| `versions`, `install`, `use`, `remove` | See [Server Versions](#server-versions) |
| `import-laragon`, `import-xampp` | See [Moving from Laragon or XAMPP](#moving-from-laragon-or-xampp) |

Put `--root <folder>` before the command when the stack folder is not the default one. A server that ends on its own is started again after 1 second, then after up to 30 seconds; after 5 ends within 2 minutes it is left stopped and `status` shows its last exit code.

## Server Versions

haskone carries a catalog of server versions: Apache from Apache Lounge, Nginx from nginx.org, PHP from windows.php.net, MariaDB from archive.mariadb.org and MySQL from Oracle's cdn.mysql.com. Each entry records the file's SHA-256, so a download that differs from it by a single byte is refused before anything is unpacked.

| Command | What it does |
| --- | --- |
| `versions [server]` | The catalog's versions, which are installed, and which one runs |
| `install <server> [version]` | Downloads a version into `bin\<server>\`, checks it and unpacks it. Without a version, the newest; `install php 8.3` takes the newest 8.3 release |
| `use <server> <version>` | Makes the stack run that version (it sets `home` in `haskone.toml`). Versions beside an install set with `home` count too, so `use php 8.3` finds the PHP 8.3 in a Laragon folder |
| `use php <version> --site <name>` | Runs that PHP for one site only; `use php default --site <name>` gives the site the stack's PHP again |
| `remove <server> <version>` | Deletes a version from `bin\` that the stack does not run |

The servers are `apache`, `nginx`, `php`, `mariadb` and `mysql` (`database` means MariaDB). Restart the stack after `use`.

MariaDB and MySQL are the same kind of server, so the stack runs one of them, from `bin\database\`. **Set up** installs MariaDB; to run MySQL instead, install it (8.4 or 9.7, the long-term support lines) and press **Use** on its card, or run `haskone-dev install mysql` and `haskone-dev use mysql 8.4`. Each keeps its own data folder (`data\mariadb` or `data\mysql`), so databases made in one are not seen by the other; export and import them (with phpMyAdmin, for example) to move them. A new MySQL data folder has a `root` user with no password, like MariaDB's. Downloads go through the system's proxy settings, and the archives stay in `downloads\`, so reinstalling needs no download.

The **Software** tab of the Localhost page does the same from the window. Each server has a card that says which version it runs, with one wrapping row of its versions: every catalog version that has a download for this system, and installs the catalog does not list. The version in use is a green pill; an installed one is a **Use …** button with a remove button beside it; one that is not installed is an **Install …** button:

- **Install** downloads, checks and unpacks a version in the background. The card shows the download's progress, then "Unpacking…". While one version of a server installs, its other Install buttons wait. If the install fails, the card says why, and Install tries again.
- **Use** makes the stack run that version from its next start; restart the stack to apply it.
- **Remove** asks first, then deletes the version's folder in `bin\`. It is not available while the stack runs, or for the version in use. The archive stays in `downloads\`.
- A server whose section is off in `haskone.toml` says so, and its versions can still be installed. A server that runs from a folder outside `bin\`, such as a Laragon folder named by `home`, shows that folder.

A PHP version for one site is set on its card under **Sites** (see [A PHP Version per Site](#a-php-version-per-site)).

## Settings

Every setting has a default, so an empty or missing `haskone.toml` works; an unknown setting stops the start with an error. Folders are relative to the file.

The ports and the sites folder can also be changed without editing the file: `haskone-dev settings` shows them, and `haskone-dev set http-port 8080` changes one (`http-port`, `https-port` with 0 for off, `database-port`, `www`). The Localhost page's Settings section runs the same command. `set` keeps the file's comments and refuses a port another server of the stack uses.

```toml
www = "www"

[apache]
port = 80
https_port = 443   # 0 turns HTTPS off
home = ""          # empty: the newest folder in bin\apache\

[nginx]
enabled = false    # on: set enabled = false under [apache], or give Nginx other ports
port = 80
https_port = 443
home = ""

[php]
port = 9100        # the first worker; each further worker uses the next port
workers = 4        # 1 to 32
home = ""

[database]
port = 3306        # MariaDB or MySQL: the folder decides
home = ""
data = ""          # empty: data\<mariadb|mysql> in the stack folder

[sites.shop]
php = "8.3"        # this site's PHP; the other sites use [php]

[[workers]]
name = "shop-queue"
site = "shop"
command = "php artisan queue:work"
```

Each section also takes `enabled = false`. All servers listen only on this PC (127.0.0.1 and ::1), so Windows does not ask to open the firewall. The database account is `root` without a password, reachable only from this PC.

## Sites and Addresses

The Localhost page calls sites **Builds**; the command line and `haskone.toml` still say sites.

Each folder in `www` is a site. The folder name in lowercase is the site name; it may hold letters, digits and hyphens, and other folders are skipped with the reason shown. When a site has a `public` or `web` folder (Laravel, Symfony, Craft), that folder is served.

### Localhost Addresses

A site `shop` answers at `http://shop.localhost` and `https://shop.localhost`, and so do its subdomains such as `api.shop.localhost`. Browsers send `.localhost` names to this PC by themselves, so these addresses work at once, without administrator rights.

`http://localhost` shows a landing page laid out like the app, with these sections:

- **Overview:** a greeting for the time of day (the same as on the app's Welcome page), whether the server runs, its address and up time, then eight tiles: servers running, CPU and memory with their curves, today's requests by the hour, builds, the local domain (on or off, and whether over HTTPS), the databases' size, and the disk space the stack takes without the builds.
- **Builds:** each build with its address. That is the local domain's (such as `https://shop.test`) once every build's name is in the hosts file, and `http://shop.localhost` until then. The other addresses are listed below it. The builds folder is named beside the heading, and a filter box appears from seven builds on.
- **Servers:** a table with each server's name, state, version, port, up time, CPU and memory.
- **Intelligence:** the AI gateways running on this computer.
- **Tools:** phpMyAdmin.

The figures come from `status.json`, which the running stack writes beside the page every 2 seconds. CPU is a share of the whole machine, and memory is the working sets of a server and every process it started. The requests and the local domain are read every 5 seconds and the sizes every 5 minutes. The button at the top right moves between the system's theme, light and dark, and the browser remembers the pick. After an update of haskone, the page changes with the next start of the stack.

**Intelligence** on the landing page lists the AI gateways running on this computer: haskone AI (port 31415), Ollama (11434) and LM Studio (1234). Each shows its model count when it gives one without a key, and its OpenAI-compatible address, with **Copy API address** and, for haskone AI, **Dashboard**. Apps and coding agents point at that address. While haskone AI runs, a card under the list shows how to use it from other tools: its address and the model `auto`, each with **Copy**, and where the key is (the Intelligence page, under **Models**, **Keys**, or **Connect** next to a coding tool there). The key itself is not on the page. The stack looks every 10 seconds, only on 127.0.0.1, and sends nothing that needs a key. haskone does not install or route through them yet (see the phase 2 plan). haskone writes it to `etc\landing\index.html` on every start, and again within two seconds when a build folder is added or removed while the stack runs; an open landing page then reloads itself. A new folder is served at `http://<folder>.localhost` right away, from the folder itself with the stack's default PHP; the next start gives it everything else (its own PHP version, a `public` folder, a Node app, HTTPS and the `.test` name). Each build shows three addresses: `http://<folder>.localhost`, which works without any setup; `<folder>.test`, which works once `haskone-dev hosts` has added it to the hosts file (see below); and `localhost/<folder>`, the same folder under `http://localhost`. Links open in a new tab. The footer names the brand's website by its domain (`homepage` in the brand file) and its source. An `index.php` or `index.html` of your own in `www` takes its place. `http://localhost/<folder>/` still serves that folder.

### Test Addresses and the Local Domain

Besides `.localhost`, every site gets a name under the stack's local domain: `.test` unless you pick another. The drop-down offers `.test`, `.internal` and `.home.arpa`, names reserved for private networks, and **Custom…**, where you type your own: a name under one of those (`shop.test`), or one of up to three labels that no public website can have (`acme`, `lan`). A custom name is refused when it ends in a real top-level domain (`.dev`, `.app`, `.com`; checked against IANA's list, built into the program) or in `.local` (Windows and other devices use it for multicast DNS), `.localhost`, `.onion`, `.arpa`, `.example` or `.invalid`, so the hosts file and the stack's certificate authority can never stand in for a real site. Unlike Laragon, whose hostname template takes any ending, a real top-level domain is never accepted: browsers send `.dev` and `.app` to the internet and require HTTPS for them. Pick it in the **Local domain** card under the builds, or run `haskone-dev set domain internal` (`domain = "internal"` in `haskone.toml`); a running stack answers to it from its next start.

`shop.test` (or `shop.internal`) needs an entry in the Windows hosts file. Run `haskone-dev hosts`: Windows asks for administrator approval once, and each site's name is written in a marked block of the hosts file, which replaces the names of the domain used before. Other lines are left as they are, and only names under the local domains, pointing at this PC, can be written. Run it again after adding or renaming sites. On the Localhost page, the **Local domain** card does the same: **Turn on** runs `haskone-dev hosts` (Windows shows the approval prompt), and the card says **On** once the hosts file lists every build. The hosts file cannot hold wildcards, so subdomains of these names do not work; use `.localhost` for them.

The stack's certificate authority may vouch only for `.localhost`, the three reserved domains and, when one is chosen, the custom domain: its name constraints forbid every other name, so trusting it cannot let anyone impersonate a real website. Laragon instead makes one self-signed certificate that lists every site. An authority that cannot vouch for the chosen domain (one made before `.internal` and `.home.arpa` were offered, or before a custom domain was picked) is retired at the next start with HTTPS on: its certificate is kept in `ssl\retired\`, its key deleted, and a new one is made, so trust it again; `haskone-dev untrust` removes the retired ones from Windows too.

The same card handles HTTPS for these names. While HTTPS is off it offers **Turn on HTTPS**, which sets the HTTPS port to 443 (Settings has the other ports); the server's next start makes the certificates. The card then offers **Trust certificate**, which runs `haskone-dev trust`: Windows asks you to confirm adding the stack's certificate authority for your Windows user, with no administrator rights. Once it is trusted the card's state reads **On, with HTTPS**, and each build card shows and opens its `https://<build>.<domain>/` address. Until the hosts file lists the names, builds keep showing the `.localhost` address; until the certificate is trusted, they show the local domain over HTTP (`http://<build>.<domain>`). Firefox uses the Windows certificates only with `security.enterprise_roots.enabled` set to `true` in `about:config`.

### A PHP Version per Site

`[sites.<name>] php` gives a site a PHP of its own: a version installed in `bin\php\` (`"8.3"` takes the newest 8.3 release) or an install folder. Each PHP the sites ask for gets its own group of PHP processes on the ports after the `[php]` ones, and only that site's scripts go to it. `haskone-dev use php 8.3 --site shop` writes the setting, and `use php default --site shop` removes it.

On the Localhost page, a build's details have a PHP drop-down with **Default** (the stack's own PHP, with its version) and every PHP version installed in `bin\php\`. Choosing one writes the setting through the command line, and a notice says what changed. A running stack uses it from its next start, so restart the stack to apply it. A site that asks for a PHP that is not installed shows that in the drop-down; install it on the **Software** tab, or choose another. The drop-down is missing when PHP is turned off or no version is installed yet.

## phpMyAdmin and Composer

Both come from the catalog like the servers: **Set up** installs them, and the Software tab has a card for each, with **Install** and **Remove** (no **Use**: the newest installed one is used).

- **phpMyAdmin** is served as the site `phpmyadmin`, at `http://phpmyadmin.localhost`, and is linked from the landing page. On the Localhost page's Builds tab it is listed under **Tools**, not counted as a build, and the Welcome page's recent builds leave it out. Sign in as `root` with no password. On every start haskone writes its `config.inc.php` with the database's port, a sign-in key kept in `etc\phpmyadmin-secret`, and a temporary folder in `tmp`. To keep your own settings, remove the file's first comment line: a file without it is left alone. A folder named `phpmyadmin` in `www` takes the name instead.
- **Composer** runs with the stack's own PHP and `php.ini`, so a build needs no PHP on `PATH`. Run `haskone-dev composer install` in a build folder, or `bin\composer.cmd`; put the stack's `bin` folder on `PATH` to type just `composer`. `bin\php.cmd` runs the stack's PHP the same way. Both files are written again on every start and after each install.

## haskone AI (the AI router)

**haskone AI** puts all your AI behind one OpenAI-compatible address and switches to the next provider when one reaches its limit. It takes free tiers, paid API keys (it can stop at a daily cap before a paid tier bills), and local models: add Ollama, LM Studio, llama.cpp or vLLM by their `/v1` address. It is in the catalog: press **Install** on its card in Software, or run `haskone-dev install ai` (about 160 MB). It is not part of **Set up**.

It starts and stops apart from the web server: with **Start haskone AI** and **Stop haskone AI** on the [Intelligence page](ai.md#starting-and-stopping-haskone-ai), or with `haskone-dev start ai` and `haskone-dev stop ai`. It runs as the server `ai` (log `logs\ai.log`), on `http://127.0.0.1:31415` only. haskone starts its server without its tray app or window, and keeps its database and encryption key in the stack's `data` folder. Add your provider keys on the Intelligence page, under [**Models**, **Keys**](ai.md#keys), and point apps and coding agents at `http://127.0.0.1:31415/v1` with the key shown there. The same is in its dashboard in the browser, opened with **Dashboard** on the Intelligence page or the landing page. The dashboard signs itself in on this computer. It carries the brand: its name and logo are the product's, its accent follows the brand colour, and a button next to the menu in its top bar switches it between the system theme, light and dark (remembered in that browser). The chat page is named after the assistant, hask, and greets you by the time of day with hask's animated face. The router's paid service and its setup commands are not shown: connect tools on the Intelligence page instead. The **Shared** page lets other devices on your network use haskone AI with keys of their own (see [Sharing on your network](ai.md#sharing-on-your-network)). The stack makes this branded copy itself and refreshes it when the router is updated; the installed program is left as it is.

```toml
[ai]
enabled = true     # false: installed but not run
port = 31415
```

A settings file from an earlier version has this section under its old name, which is still read. Each free tier's own terms apply to how you use it, and the router's makers describe it as meant for personal experimentation.

The [Intelligence page](ai.md) shows the same in the app. **Overview** lists haskone AI first while it runs, with its figures and **Dashboard**; its address for other programs is under **Models**, **Keys**. When it is not installed, the row of hask on the **Agents** tab has **Install**. Installed while llama.cpp already runs, it says to stop and start haskone AI, which picks up new servers only when it starts. Its **Models** tab has, under **Local**, the [local models](ai.md#local-models) and the other model runners on this computer. The app looks for them only while the Localhost or Intelligence page is open, at most every 10 seconds, on 127.0.0.1 and in the folders their installers use.

Below hask, the **Agents** tab lists the AI tools installed on this computer, a row each: Claude Code, Codex CLI, Gemini CLI, GitHub Copilot CLI, Qwen Code, OpenCode and Aider, found by their command on `PATH` or in the folders npm and their installers use, and the Claude and ChatGPT desktop apps. Click a row for its details: they say who makes the tool, its version when its npm package or installer names one, and whether it can use haskone AI: Codex, Qwen Code, OpenCode and Aider take an OpenAI-compatible address in their own settings, so their details have **Copy API address** while haskone AI runs; the others use their own account. **Settings folder** opens the tool's settings folder (such as `.codex` in your user folder). The app never runs a tool.

**Connect** points Claude Code, Codex CLI, OpenCode or Aider at haskone AI while it runs, after a confirmation. The app gets haskone AI's unified key through the sign-in it offers on this computer only, then writes the address, the key and the model `auto` (haskone AI picks the model by its routing) into that tool's own settings file, keeping everything else in it:

| Tool | File in your user folder | What is written |
| --- | --- | --- |
| Claude Code | `.claude\settings.json` | `env`: `ANTHROPIC_BASE_URL`, `ANTHROPIC_AUTH_TOKEN` and the model variables (haskone AI serves the Anthropic API too) |
| Codex CLI | `.codex\config.toml` | a `[model_providers.haskone]` table on the Responses API, `model_provider` and `model` |
| OpenCode | `.config\opencode\opencode.json` | a `provider.haskone` entry and `model` |
| Aider | `.aider.conf.yml` | a marked block with `openai-api-base`, `openai-api-key` and `model` |

The row then says **Uses haskone AI**, and **Disconnect** puts back the values the connection replaced (kept in the stack folder's `data\ai-connections.json`) or removes what it wrote. An open tool picks up the change when it restarts. A settings file with comments (JSONC) or that does not parse is left alone, and Aider is not connected while its own file already sets a model or an API address. A subscription such as Claude Pro or ChatGPT Plus stays with its own tool; only API keys can be routed through haskone AI.

## llama.cpp (local models)

[llama.cpp](https://github.com/ggml-org/llama.cpp) is the stack's engine for local models. It is optional: haskone AI's cloud models work without it, and if you prefer Ollama or LM Studio you can install them yourself (see [One address for every model](#one-address-for-every-model)). **Install** on the [Intelligence page](ai.md), under **Models**, **Local**, (or `haskone-dev install llamacpp`) downloads the official Vulkan build for Windows into the stack's `bin` folder, about 30 MB. It uses the graphics card through its Vulkan driver (NVIDIA, AMD or Intel) and falls back to the processor without one.

The stack then runs `llama-server` on 127.0.0.1 only, on port 31417 by default, in its router mode: it lists every model it has, loads one when a request names it, and stops the least recently used one to load another. The models are plain GGUF files in the stack folder's `data\models`, not in your user folder:

```toml
[llamacpp]
enabled = true   # false: keep it installed but do not run it
port = 31417
models_max = 1   # how many models are loaded at once
models_dir = ''  # a folder with GGUF files of your own, listed too
```

While it runs, [**Models**, **Local**](ai.md#local-models) on the Intelligence page lists the models by a readable name ("Llama 3.2 1B Instruct") with the logo of the company that makes them, or the Hugging Face logo when haskone has none for it, and loads, unloads, searches for, downloads and removes them. Without a quantization in the name llama.cpp picks Q4_K_M when the repository has it. One download runs at a time, and **Cancel** stops it. haskone AI keeps listing a removed model until you remove it in its dashboard, and requests for it then fall back to other models. llama.cpp's own chat page is at `http://127.0.0.1:31417`.

`models_dir` names a folder with GGUF files you already have, one file or folder per model. They are listed as your own files, and haskone never removes them.

Each model is registered in haskone AI under its own name as soon as it is downloaded, and again whenever both servers start, so apps and coding tools connected to haskone AI can ask for `bartowski/Llama-3.2-1B-Instruct-GGUF:Q4_K_M` like any cloud model. `haskone-dev ai-link` does the same by hand. Each model comes with its own license; check it on the model's Hugging Face page before using it in a product.

## One address for every model

When haskone AI and llama.cpp are both installed, the stack puts llama.cpp behind haskone AI as soon as both servers are ready. Apps and coding tools connected to haskone AI (`http://127.0.0.1:31415/v1`) can then ask for your local models by name, as well as for the cloud models. Run `haskone-dev ai-link` to do the same by hand (both must be running). Doing it again changes nothing; remove the provider in haskone AI's dashboard to undo it. The Localhost page and the Intelligence Overview show the two as one, haskone AI: its CPU and memory include llama.cpp, and a failure of llama.cpp shows there.

Ollama and LM Studio keep their own addresses. The Intelligence page shows them while they run.

haskone no longer runs Portable AI Studio (removed on 2026-12-25). A settings file that still has an `[ai_studio]` section works as before, and the chat models in that folder stay listed under **Models**, **Local** while `models_dir` is empty. You can still start Portable AI Studio yourself, for example for images and voices.

## Node Apps

A build whose `package.json` has a `dev` or `start` script, and that is not a PHP site, can run with the stack: its card shows **Run with server**. The stack then runs the script in the build's folder (`npm run dev`, or `npm start`) on a port of its own from 3100 up, with `PORT` set and `BROWSER=none`, and the web server forwards `name.localhost` and `name.test` to it, WebSockets included, so live reload keeps working. Vite, Astro and Angular get `--port` and `--host 127.0.0.1` added, since they ignore `PORT`. The card's logo shows Next.js, Nuxt, Astro or Vite from the build's dependencies, and **Don't run** serves the folder again. A change takes effect at the next start.

The same from the command line, which also takes a command of your own:

```powershell
haskone-dev app shop on                          # the detected script, a free port
haskone-dev app shop on --command "npm run dev" --port 3200
haskone-dev app shop proxy 5173                  # forward only, to an app you start yourself
haskone-dev app shop off
```

These write `port` and `command` in `[sites.shop]` of `haskone.toml`; `{port}` in a command becomes the port. The stack's own Node.js (`haskone-dev install node`, the current LTS lines from nodejs.org) comes first on the app's `PATH`, else the one on `PATH`. With neither, the Issues tab offers **Install Node.js**. The servers list shows each running app by its build name, with its figures; stopping the stack stops the app and every process it started.

## Workers

A worker is a background command that runs with the stack, such as a queue worker or a scheduler. Each `[[workers]]` entry has:

| Setting | Meaning |
| --- | --- |
| `name` | Letters, digits and hyphens. The log is `logs\worker-<name>.log` (`haskone-dev logs worker-<name>`) |
| `command` | The command line, as typed in a Command Prompt |
| `site` | Optional. The worker starts in the site's folder, with the site's PHP first on `PATH`, so `php artisan …` runs the PHP the site is served with |
| `cwd` | Optional working folder |
| `env`, `env_file` | Optional environment variables, inline (`env = { APP_ENV = "local" }`) or from a file of `NAME=value` lines |
| `enabled` | `false` keeps the entry without starting it |

Workers start together with the servers, so a worker that needs the database should retry until it answers, as Laravel's queue worker does. A worker that ends is started again, like a server, and `status` lists it.

## Where the Stack Lives

The stack folder holds the servers, sites, databases and logs. The app and `haskone-dev` look for it in this order:

1. `--root` on the command line, or the `HASKONE_DEV_ROOT` environment variable.
2. A `haskone` folder beside the program that holds a stack: a portable copy carries its stack along.
3. The folder chosen in the app, remembered in `stack-root.txt` in the app's data folder.
4. A `dev` folder in the app's data folder, where versions before this choice kept the stack.

With none of these, the first setup offers `haskone` beside a portable copy, else `D:\haskone` when there is a D: drive, else `C:\haskone`. **Other folder…** on the setup card and **Server folder → Change…** in Settings pick another one.

## Moving from Laragon or XAMPP

`haskone-dev --root D:\dev import-laragon D:\laragon` sets a stack folder up from a Laragon folder:

- **Servers.** Laragon's Apache or Nginx, PHP and MySQL or MariaDB in its `bin` folder are run in place: the version Laragon's settings name, else the newest. Configuration, logs and certificates are the stack folder's own.
- **Sites.** The stack serves Laragon's sites folder (`DocumentRoot` in Laragon's settings, else `www`). Each folder is a site, as in Laragon.
- **Settings.** Whether Apache or Nginx runs, whether HTTPS is on, and the ports.
- **Workers.** Each line of Laragon's `usr\Procfile` becomes a `[[workers]]` entry; `autorun` lines are on, the others off.
- **Databases.** Copied from Laragon's data folder into the stack folder. Stop Laragon's database first: the import refuses to copy a running one. `--data skip` starts with an empty database instead. `--data use` runs the databases in Laragon's own folder, which then changes; use it only with a copy of a Laragon folder.

The import never runs or changes anything in the Laragon folder. Laragon's ports are kept, so stop Laragon before `haskone-dev start`, or change the ports in `haskone.toml`. Commands in Laragon's Procfile that use `$NAME` need `%NAME%` instead, which the import points out.

`haskone-dev --root D:\dev import-xampp C:\xampp` does the same from an XAMPP folder: its Apache, PHP and MariaDB or MySQL run in place, `htdocs` becomes the sites folder, the ports come from `apache\conf\httpd.conf`, `extra\httpd-ssl.conf` and `mysql\bin\my.ini`, and the databases in `mysql\data` are copied (`--data` as above). XAMPP's own Apache configuration and virtual hosts are not read. Stop XAMPP's servers first. The Localhost page's **Use Laragon** and **Use XAMPP** run these imports.

## Opening a Site in an Editor

Each build on the Localhost page's **Builds** tab has an **Open in…** button that opens its folder in a code editor. It opens the editor you picked last, for every site; the arrow beside it lists every editor found, to pick another. haskone finds these where their installers put them: Studio, VS Code (and Insiders), Cursor, Windsurf, Google Antigravity, Kiro, Trae, VSCodium, Zed, PhpStorm, WebStorm, Sublime Text and Notepad++, each with its own icon, and Windows Terminal. The same menu opens the build's folder or its address in the browser. When none is found, the button reads **Get Studio**: it downloads Studio, shows the progress and opens the build in it. While Studio is not installed, the menu offers the same.

The command line does the same: `haskone-dev editors` lists the editors found, and `haskone-dev open shop --in vscode` opens the `shop` site in one (without `--in`, the first found). An editor installed somewhere else, or one haskone does not know, is set in `haskone.toml`:

```toml
[editors.vscode]
exe = 'D:\Tools\VSCode\Code.exe'

[editors.fleet]
name = "Fleet"
exe = 'D:\Tools\Fleet\Fleet.exe'
```

## Editing a Site in Studio

Studio, haskone's visual editor, shows a running site in a preview, and the AI coding agent on your computer (Claude Code, Codex and others) changes the site's files when you point at part of the page and say what you want. It is part of haskone and opens in a window of its own. To keep the installer small, haskone downloads it (about 170 MB) the first time you choose **Get Studio**; there is no second installer. `haskone-dev install studio` does the same. Studio's first release is not out yet; until then the download says that it failed, and an installed [Gui](https://github.com/brijr/gui), the open-source app Studio is based on, is opened in its place.

**Open in… → Studio** on the page, or `haskone-dev studio shop` (or `gui shop`, as before), opens the `shop` site and shows it running straight away. There is no address or start command to enter. If the stack is not running, it is started in the background; the preview says it is waiting and shows the site as soon as it answers. The stack keeps running when you close Studio, until `haskone-dev stop`; its output goes to `logs/start.log`. If Studio is open already, the site opens in it as another tab.

The first time, the chat asks whether your agent may work in the project, because an agent loads the project's own settings, which can run commands. The site shows without that answer.

The preview uses the site's `.localhost` address, such as `https://shop.localhost/`, because you can point at the page only on `localhost` and `*.localhost` addresses, not `.test`. The address is HTTPS once you have run `haskone-dev trust`, and HTTP before that, because the preview refuses a certificate that is not trusted.

A site with a `package.json` dev script, such as Laravel with Vite, shows the PHP site as well. To run the script and preview its page instead, choose **Start Dev Server** from the menu beside the address.

The Studio uses the agents you already have, including the Claude Code or Codex inside the extension of VS Code and similar editors. It is light or dark as Windows is; the button beside the chat button switches between light and dark, and **Settings → General → Theme** can put it back to **System**.

## With an Installed Gui

Gui does not take an address. `haskone-dev studio shop` opens the folder in it and prints two values to enter once in Gui's start command for that project:

- **Start command:** `"<path>\haskone-dev.exe" --root "<stack folder>" attach shop`. It starts the stack in the background unless it is already running, prints the site's address when every server is ready, and then waits. Gui ends the command when you close the preview or Gui itself; the stack keeps running.
- **Address:** the site's `.localhost` address, as above.

haskone uses its own Studio when it is there, else Gui in its usual folder (`%LOCALAPPDATA%\Programs\Gui`). For a program somewhere else, set it in `haskone.toml`:

```toml
[studio]
exe = 'D:\Apps\Gui\Gui.exe'
```

Files written before the rename call this section `[gui]`; that name still works.

## HTTPS Certificates

On first start, the stack creates a certificate authority of its own in `ssl\ca` and issues a certificate for each site in `ssl\sites`. The authority can vouch only for `.test` and `.localhost` names, and for no IP address, so even a stolen key could not be used for a real website.

### Trusting the Authority

Browsers warn about the certificates until the authority is trusted. `haskone-dev trust` adds it to the current user's trusted root certificates; Windows shows a confirmation, and no administrator rights are needed. `haskone-dev untrust` removes it again.

Firefox uses its own certificate store. To use the Windows store, set `security.enterprise_roots.enabled` to `true` in `about:config`.

### Certificate Lifetimes

The authority is valid for 10 years. Site certificates last 397 days, the longest browsers accept, and are issued again on start 30 days before they expire, when a site's names change, or when the authority is replaced.

## Common Problems

When the stack cannot start, `start` says why and lists what can be done, numbered. `haskone-dev diagnose` runs the same checks at any time: who holds each port the stack needs (behind Windows' own web server HTTP.sys too, which is how IIS shows up), another database server holding the data folder, a server that keeps stopping (with the lines of its log that say why, and what its exit code means), certificate trust, and a Firefox set to ignore the Windows certificate store.

`haskone-dev diagnose --fix <number>` takes one of the listed actions after you confirm it: ending a program that holds a port, or moving the stack to a free port. Stopping a Windows service such as IIS needs administrator rights, so `diagnose` gives the command to run in an administrator terminal instead of running it.

| Problem | What to do |
| --- | --- |
| "Port 80 is used by Skype (Skype.exe, PID …)" | Another program holds the port. Close it, or move the stack to another port: `diagnose` offers both |
| "Port 80 is used by IIS (the W3SVC service, …) through HTTP.sys" | IIS is on. Stop the service as `diagnose` shows, or use another port |
| "The database's data folder … is in use by …" | Another MySQL or MariaDB, for example XAMPP's or Laragon's, runs on the same data folder. Stop it first |
| "Apache is not installed" or "… is not found" | Run `haskone-dev install apache` (or the server named), unpack it into `bin\<server>\<version>\`, or set `home` |
| "… SHA-256 is …, the catalog expects …" | The download is not the file the catalog names: nothing was unpacked. Try again later or through another network; the server may have replaced the file |
| "PHP 8.2, which a site in [sites] asks for, is not installed" | Run `haskone-dev install php 8.2`, or change the site's `php` |
| A server keeps restarting | `start` shows the log lines that explain it; `haskone-dev logs <name>` shows more. Security software can end servers it does not know; the stack starts them again, and an exclusion for the stack folder helps. If it removed a server's program, the finding says so |
| "A DLL it needs is missing (0xC0000135)" | Install the latest Microsoft Visual C++ Redistributable (x64) |
| The browser warns about the certificate | Run `haskone-dev trust`, then restart the browser |
| `curl` reports a revocation error | Windows' TLS library checks revocation, which a local authority cannot answer; add `--ssl-no-revoke` |
| `.test` addresses do not open | Run `haskone-dev hosts`, and check that no VPN or proxy handles them |
| The security software's window opens when the Localhost page checks or starts the stack | It is checking `haskone-dev.exe`, which the page runs in the background. Allow it, or add an exclusion for the app's folder |
