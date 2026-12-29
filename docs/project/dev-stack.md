# Dev stack: milestones M1 to M5

Status: 2026-12-23, in progress on branch `yankhara/m0`. This page describes milestones M1 to M5 of the [phase 1 plan](phase-1-plan.md#10-milestones). M1: Apache, PHP and a MariaDB or MySQL server, started, supervised and stopped from a command line. M2: a site per `www/` folder, HTTPS from a local certificate authority, and Nginx as an alternative ([below](#m2-sites-and-https)). M3: server versions from a catalog, a PHP version per site, workers, and the import from Laragon ([below](#m3-versions-workers-and-import)). M4: diagnosis, which explains why a server cannot start and offers what fixes it ([below](#m4-diagnosis)). The user guide is [docs/guide/dev-stack.md](../guide/dev-stack.md).

## Using it

```text
haskone-dev [--root <folder>] init | start | stop | status | logs [name]
```

Build it with `cargo build -p haskone-cli`; the program is `target/debug/haskone-dev.exe`.

| Command | What it does |
| --- | --- |
| `init` | Creates the stack folder with `bin/`, `www/` and a commented `haskone.toml` |
| `start` | Checks installs and ports, writes the servers' configuration, creates the database's data folder on first start, starts everything and stays in the foreground. Ctrl+C or `stop` ends it |
| `stop` | Asks a running `start` to stop the servers in order and waits for it |
| `status` | Each server's state, process id, port and restart count |
| `logs [name]` | The last 40 lines of a server's log; without a name, the list of logs |

The stack folder is `--root`, else the `HASKONE_DEV_ROOT` environment variable, else `%LOCALAPPDATA%\<identifier>\dev`.

### The stack folder

```text
<root>/
  haskone.toml            ports, PHP worker count, where each server is installed
  bin/<service>/<version>/ installed servers; the newest version is used by default
  etc/                     configuration generated on every start (do not edit)
  data/<mariadb|mysql>/    the database's data folder
  logs/                    apache.log, php-1.log, database.log, ... plus the servers' own logs
  run/                     supervisor.json, status.json, stop.request
  tmp/                     PHP uploads and sessions
  www/                     the sites; http://localhost lists them on a landing page
```

### The settings file

Every setting has a default, so an empty or missing file works. Unknown settings are errors.

```toml
www = "www"

[apache]
port = 80
home = ""          # empty: newest folder in bin/apache/

[php]
port = 9100        # first worker; each further worker uses the next port
workers = 4
home = ""

[database]
port = 3306
home = ""          # MariaDB or MySQL: the folder decides
```

Each section also takes `enabled = false`. A `home` may point at an existing install, for example a version folder in a Laragon `bin/` folder; such folders are only read and run, never changed, and every file the servers write goes to the stack folder.

## How it works

| Part | Where | Notes |
| --- | --- | --- |
| Supervisor | `crates/haskone-core/src/supervisor.rs` | One thread per program. A program counts as started when it accepts connections on its port. Output goes to `logs/<name>.log` with the supervisor's own notes; logs over 10 MB move to `.log.1` at start. A program that ends on its own restarts after 1 s, then 2, 4, … up to 30 s; after 5 ends within 2 minutes the supervisor gives up and shows the last exit code. Stopping runs the program's stop command (the database's `shutdown`), waits up to 15 s, then ends the program with everything it started |
| Stack | `crates/haskone-core/src/stack.rs` | Reads `haskone.toml`, finds the installs, checks every port before starting, writes the configuration, checks it with `httpd -t`, and creates the database's data folder with `mariadb-install-db` or `mysqld --initialize-insecure` |
| Templates | `crates/haskone-core/src/templates.rs` | `httpd.conf`, `php.ini` and `my.ini` |
| Platform | `crates/haskone-platform/src/windows.rs` | Which process holds a port (Argus's connection list and service list), job objects so no server outlives the supervisor, Ctrl+C handling, servers started without a console window |
| Command line | `crates/haskone-cli/src/main.rs` | `start` and the other commands talk through the files in `run/` |

Design choices:

- **Loopback only.** Apache, PHP and the database listen on 127.0.0.1, so nothing outside the machine can reach them and Windows never asks to open the firewall. MySQL's X protocol, which would listen on every interface, is switched off.
- **PHP through FastCGI workers.** Apache passes `.php` requests to several `php-cgi` processes through `mod_proxy_balancer`, because one `php-cgi` serves one request at a time. If a worker crashes, Apache uses the others until it is back. `PHP_FCGI_MAX_REQUESTS=0` keeps workers from ending after 500 requests. Two Apache details are needed for this: `ProxyFCGIBackendType GENERIC`, so PHP gets the plain file path, and a `ProxyFCGISetEnvIf` rule that removes the slash Apache puts in front of a Windows drive letter (`/D:/www/index.php`).
- **Ports are checked first.** A taken port stops the start with the program that holds it and what can be done about it ([M4](#m4-diagnosis)).
- **Database account.** `root` without a password, reachable only from this machine, as in Laragon and XAMPP.
- **PHP extensions.** The ones Laravel, Symfony and WordPress expect are switched on when the PHP build has them, plus OPcache.

## Checked so far

On Windows 11, with Apache 2.4.66, PHP 8.4.12 (NTS) and MySQL 8.4.3 from an existing Laragon folder, on ports 18080, 19100–19101 and 13306 next to a running Laragon:

- With the default ports, `start` refused and named Laragon's `httpd.exe` and `mysqld.exe` as the programs holding ports 80 and 3306.
- On free ports, MySQL's data folder was created on the first start, and all four programs were ready within 2 seconds.
- A PHP page connected to the database. Requests alternated between the two PHP workers. A `.htaccess` rewrite to `index.php` worked.
- Ending Apache or a PHP worker from outside restarted it within a second. While a worker was down, no request failed.
- `stop` shut MySQL down cleanly ("Shutdown complete") and stopped everything in about 2 seconds.
- MariaDB 12.3.4 (official ZIP, SHA-256 checked) unpacked into `bin/database/` was found without a `home` setting. `mariadb-install-db` created its data folder, PHP connected, and `stop` shut it down cleanly in about a second.
- Unit tests: 23 in `haskone-core` (catalog, templates, configuration, supervisor restarts and stops) and 5 in `haskone-platform`.

Antivirus behaviour monitoring may end the servers. During the MariaDB run, Apache and both PHP workers were ended from outside about 12 seconds after start, with no error in their logs. AVG was running at the time. The supervisor restarted them within a second. Signed builds should make this rarer; a note in the app's diagnosis is worth adding.

Not checked yet:

- **Other systems.** macOS and Linux build the crates but have no platform implementation yet. There, port owners are not named (only "in use"), and servers are not grouped with their child processes.

## M2: sites and HTTPS

Decisions (2026-12-20, by the project owner):

- **Addresses:** both. Every site answers at once as `<site>.localhost`, which browsers send to this machine by themselves, with no administrator rights. `<site>.test` is added to the hosts file on request, through an administrator prompt.
- **Certificates:** the `rcgen` crate, so the same code works on every system.
- **Trust:** the current user's root store, without administrator rights. Windows shows its own confirmation once.

### Commands added

| Command | What it does |
| --- | --- |
| `sites` | Lists the sites, their addresses, and what still needs doing (hosts file, trust) |
| `hosts` | Writes each site's `.test` name to the hosts file. Without administrator rights it starts itself again through the UAC prompt |
| `trust` / `untrust` | Adds or removes the local certificate authority in the user's root store |

`start` prints the same site list once the stack is ready.

### Sites

Each folder in `www/` is a site (`crates/haskone-core/src/sites.rs`). The folder name in lowercase is the site name. It may hold letters, digits and hyphens; other folders are skipped, with the reason shown. When the site has `public/` or `web/`, that folder is the document root (Laravel, Symfony, Craft).

A site `hello` answers to `hello.test`, `*.hello.test`, `hello.localhost` and `*.hello.localhost`. The hosts file cannot hold wildcards, so only `hello.test` itself goes there. Subdomains work through `.localhost`.

### Certificates

`crates/haskone-core/src/certs.rs` creates the authority in `ssl/ca/` on first use. It issues one certificate per site, plus one for `localhost`, in `ssl/sites/`.

- **Name constraints.** The authority's constraints permit only `.test` and `.localhost` names and exclude every IP address. A stolen key could not vouch for a real website (risk in section 13 of the plan).
- **Lifetimes.** The authority is valid for 10 years. Site certificates last 397 days, the longest browsers accept, and are issued again 30 days before expiry.
- **Reissuing.** A certificate is also issued again when the site's names change, or when the authority is replaced.

### Hosts file

`crates/haskone-core/src/hosts.rs` keeps haskone's entries in one marked block and leaves every other line as it is. Only `<label>.test` names pointing at 127.0.0.1 and ::1 can get into the block. So the elevated run, which only recomputes the names from `www/`, can never redirect another name.

The elevated run is `haskone-dev hosts --elevated`, started through `ShellExecuteEx` with the `runas` verb. It has no visible console, so it leaves its message in `run/hosts-result.txt` for the first run to print. This replaces the separate helper of the plan for now; the plan's pipe-based helper is still the goal for the app.

### Web servers

- **Ports.** `[apache]` and `[nginx]` both take `port` and `https_port` (`0` turns HTTPS off). Nginx is off by default; both can run at once on different ports.
- **Loopback.** Both servers listen on 127.0.0.1 and ::1, because browsers try ::1 first for `*.localhost`.
- **Default host.** The first virtual host is `localhost` and serves `www/`.
- **Nginx and front controllers.** Under Nginx, requests that match no file go to the site's `index.php`, as `.htaccess` front controllers do under Apache. `.ht*` files are refused.
- **`SSLKEYLOGFILE`.** The supervisor clears this variable for the servers it starts. Security software can set it machine-wide (AVG sets it to a pipe of its own on this machine). OpenSSL then writes every TLS session key to that pipe, and Apache logged doing so before the change.

### M2 checks

Run on Windows 11 next to a running Laragon, with Apache 2.4.66 and Nginx 1.28.2 from the Laragon folder:

- **Sites.** Two sites, `hello` and `shop` (with `public/`), plus one skipped folder, `Bad_Name`.
- **Apache.** HTTP and HTTPS worked for `hello.localhost`, `api.hello.localhost` and `shop.localhost`. Certificates were checked against the local authority with curl's `--cacert`. `shop` was served from `public/`. `hello.test`, resolved to 127.0.0.1 and to ::1 by curl's `--resolve` (the hosts file was not touched), worked too.
- **Wrong name.** A name outside the constraints (`evil.example`) failed certificate verification, as intended.
- **Nginx.** The same checks passed. `/some/route` reached `index.php`, `/.htaccess` was refused with 403, and the stop ran Nginx's own graceful quit.
- **Session keys.** After the `SSLKEYLOGFILE` change, Apache no longer logged that it was writing key material.
- **Unit tests.** Sites, hosts-file editing, certificates (constraints, signature, lifetime, reissuing) and both web server templates.

Not checked yet:

- **`hosts` and `trust` on a real desktop.** They change system settings and show Windows prompts, so they were not run on the development machine. No lab VM is set up on it. The text editing behind `hosts` is covered by unit tests; the UAC start and the trust store change are not.
- **Firefox.** It needs `security.enterprise_roots.enabled` to use the Windows store; `trust` says so.
- **Revocation.** curl with Windows' TLS library checks revocation and fails on a local authority (`--ssl-no-revoke` avoids it). Browsers do not check revocation for locally trusted roots, but this was not tested in a browser.
- **IPv6.** A machine with IPv6 switched off may refuse the `[::1]` listeners. Not tested.

## M3: versions, workers and import

Milestone M3 adds the server catalog, a PHP version per site, workers and the Laragon import. Decisions (2026-12-20): the catalog ships inside the program; per-site settings live in the stack's `haskone.toml` (`[sites.<name>]`), not in the sites' folders, so imported Laragon sites are not written to.

### Commands for versions and import

| Command | What it does |
| --- | --- |
| `versions [service]` | The catalog's versions; which are installed and which one runs |
| `install <service> [version]` | Downloads into `downloads/`, checks the SHA-256, unpacks into `bin/<folder>/<id>-<version>/` |
| `use <service> <version> [--site <name>]` | Sets `[<section>] home`, or `[sites.<name>] php`, keeping the file's comments (`toml_edit`) |
| `remove <service> <version>` | Deletes an installed version, unless the stack runs it or is running |
| `import-laragon <folder> [--data copy\|use\|skip] [--force]` | Writes `haskone.toml` from a Laragon folder |

### Catalog and installs

- **Catalog files** (`crates/haskone-core/catalog/*.toml`) are compiled into the program, so the program's signature covers them, and a test parses every file. Each service names its `exe` relative to an install (`bin/httpd`); each download's `entry` must end with it, and what comes before (`Apache24/`) is the folder that gets unpacked. `folder` puts MariaDB in `bin/database/`. `mirrors` lists other addresses of the same file (PHP moves superseded releases to `archives/`).
- **Sources of the checksums:** PHP from windows.php.net's `sha256sum.txt`, MariaDB from its download API, Apache from the checksum file Apache Lounge publishes beside each build. Nginx publishes only PGP signatures, so its two values were computed from the downloads on 2026-12-20 (trust on first use). Apache Lounge keeps only its current build online, so the Apache entry needs updating when the build changes.
- **Install steps** (`crates/haskone-core/src/install.rs`): an archive already in `downloads/` is reused only when its checksum matches; otherwise each address is tried in turn and the file is checked before it is kept. Unpacking goes to a hidden `.…partial` folder, refuses names outside the folder (`enclosed_name`) and archives over 4 GB, checks that the program is there, then renames the folder into place. The network code (`reqwest`, system TLS and proxy) is in `haskone-cli` behind the `Fetch` trait.

### A PHP version per site

`[sites.<name>] php` is a version (`8.3` matches the newest 8.3.x by whole numbers, not 8.30) or an install folder. Versions are looked for in `bin/php/` and beside `[php] home`, so a Laragon `bin/php` folder's other versions count. Each distinct value gets a pool (`php1`, `php2`, …) of `[php] workers` processes on the ports after the `[php]` pool, with its own `php.ini` in `etc/php/<pool>/`. Apache gets a balancer per pool and a `<FilesMatch>` in the site's virtual hosts that sends its scripts to it; Nginx gets an upstream per pool and the site's `fastcgi_pass`.

### Workers

`[[workers]]` entries (`crates/haskone-core/src/workers.rs`) run through the system shell: `cmd /D /S /C "<line>"` on Windows, passed as typed with `raw_arg`, because Rust's own quoting does not match what cmd reads and Procfile lines carry quoted paths; `sh -c` elsewhere. A worker with a `site` starts in the site's folder with the site's PHP first on `PATH`. They are supervised like servers (restarts, logs, `status`). They start with the servers, not after them.

### Laragon import

`crates/haskone-core/src/laragon.rs` reads `usr/laragon.ini` (`Use`, `DocumentRoot`, `SSLEnabled`, `DataDir`, and `Version` and port keys when present), the version folders in `bin/`, the database folder `<DataDir>/<flavor>-<major.minor>` and `usr/Procfile`. Procfile lines become workers: `autorun` turns one on, `PWD` and `env_file` set its folder and environment file (relative to the Laragon folder), other `NAME=value` words its environment. The databases are copied by default; the copy refuses while Laragon's database holds its files (the Restart Manager, through Argus's file-lock code, which `haskone-platform` now uses for `file_lockers`). `--data use` runs them in place and is meant for a copy of a Laragon folder.

### Opening a site in Gui

`gui <site>` and `attach [site]` (`crates/haskone-cli/src/gui.rs`, with the address and lookup logic in `crates/haskone-core/src/gui.rs`) are the command-line form of the "Open in Gui" button planned for the M5 site screens, which will call the same code. Gui (github.com/brijr/gui, Electron) takes a project folder on its command line, and a running Gui is handed the folder instead of starting twice. It accepts no address, so a PHP site needs a start command and address set once in Gui. Its element picking accepts only `localhost` and `*.localhost`, hence the `.localhost` address.

Gui runs a start command in a pseudo-terminal through `cmd /d /s /c` and ends it with `taskkill /PID <pid> /T /F` whenever a preview closes, the project changes or Gui quits. Run in the foreground, the stack would be killed with it and the database would not shut down cleanly. `attach` therefore starts the stack through a hidden `start-detached` helper. The helper starts `start` with no console, in its own Ctrl+C group, out of the caller's job object where allowed (`Platform::spawn_detached`), with its output in `logs/start.log`, writes its PID to `run/start.pid` and exits, so the stack has no living parent for `taskkill /T` to follow. The helper gets only null standard handles: a detached program inherits them, and one holding a pipe or Gui's terminal would keep it open as long as the stack runs (the first version waited on such a pipe forever). `attach` prints `Ready: <address>` once `run/status.json` shows every server running, then waits until the stack stops.

### M3 checks

On Windows 11 next to a running Laragon:

- **Install.** `install php 8.3` and `install nginx 1.30` downloaded the real archives, matched the pinned SHA-256 and unpacked; `versions` marked the one in use. A cached archive with bytes appended was detected and downloaded again. `remove` refused the PHP in use and removed Nginx.
- **Downloaded servers.** The catalog's PHP 8.3.38 (NTS) and Nginx 1.30.9, as installed, ran a stack on their own (Apache and the database off): `hello.localhost` answered over HTTP and HTTPS, a route with no file reached `index.php`, `/.htaccess` was refused with 403, repeated requests all succeeded, curl, mbstring, openssl, pdo_mysql, mysqli, zip and OPcache were loaded, and `stop` ended everything cleanly.
- **Downloaded Apache and MariaDB.** `install apache` (2.4.72) and `install mariadb` (12.3.4) downloaded, passed the SHA-256 check, and `use` wrote their `home` into `haskone.toml`. With the catalog's PHP 8.3.38 they ran a stack on test ports: the database was set up on first start, `hello.localhost` answered over HTTP and HTTPS, a page reached MariaDB through both mysqli and PDO, a `.htaccess` rewrite sent a route with no file to `index.php`, `/.htaccess` itself was refused with 403, and the `mariadb` client created, filled and dropped a test database. `stop` ended everything cleanly. MariaDB logs a harmless warning that it does not know `loose-mysqlx`, which the generated settings keep to stop MySQL's X protocol.
- **Import.** `import-laragon D:\laragon` refused to copy the databases, naming Laragon's `mysqld.exe` and its `ibdata1`. With `--data skip` it found Laragon's Apache 2.4.66, PHP 8.4.12, MySQL 8.4.3, HTTPS on, 34 sites (one folder skipped) and the Procfile's worker. The Laragon folder was only read.
- **Run.** A copy of that configuration, moved to test ports and a test sites folder, with the imported worker replaced by a harmless one, started with Laragon's servers in place. `use php 8.3 --site old83` found Laragon's PHP 8.3.30 beside the configured 8.4. Over HTTP and HTTPS, `new84` answered with PHP 8.4.12 and `old83` with PHP 8.3.30. The worker (`site = "old83"`, a quoted `php -r` line) printed PHP 8.3.30, so `PATH` and the quoting worked; ended from outside, it was restarted within a second. `stop` ended everything.
- **Full import.** With Laragon's MySQL stopped, `import-laragon D:\laragon` copied its 2.9 GB of MySQL 8.4 data in 23 seconds. The stack started on Laragon's own ports with Laragon's Apache 2.4.66, PHP 8.4.12 and MySQL 8.4.3, the imported scheduler worker turned off (Laragon's copy was still running). MySQL opened the copy (87 databases, 3,284 tables) and was ready after 18 seconds. All 34 sites answered 200 over HTTPS and HTTP on their `.test` names, which Laragon's hosts entries already point here, including the 15 that read MySQL on port 3306. The first run found two gaps against Laragon, now fixed: Apache lacked `access_compat`, so a site whose `.htaccess` uses Apache 2.2's `Order` and `Deny` failed with 500, and `autoindex`, so folders with no index page gave 404 instead of a listing. `expires`, `filter` and `deflate` are now loaded as well, for the guarded cache and compression blocks in sites' `.htaccess` files. Two apps refuse their `.localhost` name by their own host rules; under Laragon they are only reached by `.test`.
- **Gui commands.** `gui hello` without Gui installed named the folder it looked in and the releases page, and an unknown site was named. With `[gui] exe` set to a stand-in program that opens no window, `gui hello` started it on the site's folder and printed the start command and `http://hello.localhost:18082/` (HTTP, since the test authority is not trusted). `attach hello` was run as Gui runs it, through `cmd /d /s /c`, from a stopped stack: it printed `Ready:` after about 8 seconds, and the first request after it got 200 from a page reading MariaDB. `taskkill /T /F` on the cmd process then ended cmd and `attach` but none of the stack, which kept answering. A second `attach` on the running stack ended by itself when `stop` was run elsewhere, and every test port was free afterwards.
- **Real Gui.** Gui 0.1.0-alpha.45 built from source (no `GUI_OFFICIAL_BUILD`, so no account, analytics, crash reports or update checks; the compiled code holds none of those addresses), with the start command and address in its `start-commands.json`. `gui hello` opened the folder; after the developer agreed to Gui's start card, Gui ran `cmd.exe` → `haskone-dev attach hello` from a stopped stack, the stack started with its supervisor's parent already gone, and the preview showed the PHP page at `http://hello.localhost:18082/` (Apache logged Gui's Electron user agent over `::1`). Closing the preview ended `attach` and left the supervisor and every server running under the same process IDs; `stop` then shut MariaDB down cleanly. The official build asks for a Gui account before it opens any project.
- **Unit tests:** 60 in `haskone-core` (catalog files, installs with a fake download, unpack refusals, Procfile and env files, the import against a Laragon-shaped folder, pools, site PHP lookup, settings edits, templates and their Apache modules, Gui's program lookup, preview address and start command) and 8 in `haskone-platform`.

Not checked yet:

- **`--data use`,** which runs the stack on Laragon's own data folder.
- **Element picking** (Gui's Design mode) on a `.localhost` page, and an agent changing a PHP site through Gui.
- **Pages beyond each site's home page,** and the imported worker running in place of Laragon's.

## M4: diagnosis

Section 7 of the plan: when the stack cannot start, collect the evidence and show one plain finding with the actions that fix it.

### The diagnose command

```text
haskone-dev diagnose [--fix <n> [--yes]]
```

`diagnose` lists every finding with its evidence and numbered actions. `start` prints the same findings when it refuses to start, and a finding for each server the supervisor gives up on. `--fix <n>` finds everything again, shows what action `n` will stop or change and asks before doing it (`--yes` answers for the user). Two actions run from here: ending a program that holds a port or the data folder, and moving the stack to a free port in `haskone.toml`. Stopping a Windows service such as IIS needs administrator rights, so `diagnose` shows the `net stop` command to run instead of running it; doing it through the privileged helper is a decision for later.

### Findings

| Check | Evidence | Finding and actions |
| --- | --- | --- |
| A port the stack needs is taken | Argus's connection list, the service list, and the program's path | "Port 80 is used by Skype (Skype.exe, PID 4312)." Programs and services from IIS, XAMPP, Laragon, WampServer, MAMP and other stacks are named as such. **End it** / **Use port 8080** (the first free one, never one the stack uses) |
| Port held by the System process | Windows' web server HTTP.sys: `netsh http show servicestate view=requestq`, which needs no administrator rights | "Port 80 is used by IIS (the W3SVC service, PID …) through HTTP.sys", with the registered addresses. **Stop the service** (as administrator) / **Use another port** |
| The database's data folder is held | Restart Manager on `ibdata1`, `aria_log_control` and the other files a server keeps open | "The database's data folder … is in use by MySQL from XAMPP (mysqld.exe, PID …)." **End it** |
| A server keeps stopping | Its exit code and the lines of its logs from this run that name a failure, each once | Exit codes explained: `0xC0000135` (a DLL is missing: the Visual C++ Redistributable), `0xC000007B`, `0xC0000139`, `0xC0000005`, `0xC0000022`. A server whose program is gone gets "antivirus software may have removed it" |
| HTTPS warnings | The trust store; Firefox's `prefs.js` | The authority is not trusted yet: run `trust`. A Firefox profile with `security.enterprise_roots.enabled` set to false: how to change it |

While the stack runs, its own servers hold its ports, so `diagnose` then looks at the servers that failed (from `run/status.json`, which now keeps each server's last exit code) and at certificate trust.

Ending a program checks again, through the open process handle, that the process ID still belongs to the same program, so an ID reused since the listing ends nothing. The System process and `haskone-dev` itself are never ended. The code is in `crates/haskone-core/src/diagnosis.rs` (no dependency on the stack's settings, so the stack uses it without a cycle), `crates/haskone-cli/src/diagnose.rs`, and `Platform::http_queues` and `Platform::end_process` in `crates/haskone-platform`.

### M4 checks

On Windows 11, against the M3 test stack (Apache 2.4.72, MariaDB 12.3.4, PHP 8.3.38) and a second stack with a stand-in PHP. Every program that held a port or file was a stand-in started for the test:

- **Busy port.** A Node.js listener on Apache's port: `diagnose` and `start` named it with its path and offered to end it or move Apache to the next free port. Declining changed nothing; accepting changed only that line of `haskone.toml`, comments kept. `--fix 1` ended the listener, and `diagnose` then found the port free.
- **HTTP.sys.** A PowerShell `HttpListener` registered `http://localhost:18082/`, so the port belonged to the System process. `diagnose` read the request queues without administrator rights and named PowerShell and the registered address. A real IIS was not available.
- **Data folder.** A Node.js process holding `ibdata1` open (read-only) was named by `diagnose` and `start`, and `--fix 1 --yes` ended it.
- **A server that keeps stopping.** A stand-in `php-cgi.exe` exiting with `0xC0000135` was restarted four times, then reported as a missing DLL with its log line once; `start` exits with an error when every server failed. One that moved itself away on its first run, as a quarantine does, was reported as gone with the antivirus advice. In the full stack, with Apache and MariaDB running and both PHP workers failed, `diagnose` gave the same finding from `run/status.json`.
- **Ending the wrong process.** A unit test asks to end a running process under another program's path: refused, and the process keeps running.
- **Ctrl+C and closing the console.** `start` ran in a console of its own with a hidden window, and a helper attached to it to send the event. The first Ctrl+C did nothing: a program started by one that ignores Ctrl+C inherits that setting, which this test environment's shell had. `start` now takes Ctrl+C back when it sets its handler, and then stopped the servers in order, with MariaDB logging "Shutdown complete". Closing the window did the same within the seconds Windows allows.
- **Unit tests:** 73 in `haskone-core` (12 for diagnosis: holder names, HTTP.sys owners, alternative ports, lock findings, log lines of the latest run, exit codes, Firefox settings) and 11 in `haskone-platform` (the `netsh` output and URL ports, ending a process only while it runs the expected program).

Not checked yet: a real IIS, Skype or XAMPP (the plan's test machine), and a real antivirus quarantine.

## M5: the Localhost page

The app has a **Localhost** page (`Page::Stack`, Ctrl+6). The page lives in `src-gpui/src/frontend/pages/stack.rs`; the host side is `src-gpui/src/commands/dev_stack.rs`.

### How the page works

The page reads the stack directly and leaves every change to the command line.

- **Reading:** the host reads the stack folder with `haskone-core` (settings, sites, `run_state::read` for the supervisor and server states) on every poll. Diagnosis runs `haskone-dev diagnose --json`. Because it probes ports and files, it runs only when the page opens, after a start or stop settles, and on **Check again**.
- **Changing:** every change goes through `haskone-dev`, which is found through `HASKONE_DEV_CLI`, else beside the app. A development build runs from a copy in `target/native-dev/runs/`, so when the command line is not beside it, it uses the one cargo builds in `target/debug` (or `CARGO_TARGET_DIR`); `start.bat dev` builds both. Without the command line, Start is plain and greyed out, and the Problems card says problems cannot be checked rather than "Checking…". Without a set-up stack it says there is nothing to check yet. Start runs `init` when the folder has no `haskone.toml`, then `start-detached`. Stop writes `run/stop.request`. A fix runs `diagnose --fix <n> --yes --expect "<text>"` after the app's own confirmation. `--expect` refuses if the finding changed in the meantime. From an elevated app, the command line is started at normal privilege through `argus_app::tasks`.
- **Opening:** site addresses must be `http` or `https`. A site's folder must lie under `www`.
- **Answers:** `devStack` (the view) and `devStackFindings` (the view with `findings`); both can be given in a fixture.
- **Names:** the tab is "Localhost" (chosen on 2026-12-23 over "Dev stack" and "Dev", because phase 2's local AI servers belong on it too and it does not read as a developer-only page). The top card is "Server" (2026-12-24: "Local server" under the Localhost tab said the same thing twice); the tray, the window menu and the landing page, with no tab around them, keep "Local server". The side list is Overview, Problems, Servers, Versions and Sites, and the search box reads "Search Localhost". The code keeps the names `Page::Stack`, `stack.*` and `dev_stack`.
- **Layout (redesigned 2026-12-25):** Localhost and Intelligence share one frame laid out as the process page is (`frontend/pages/desk.rs`): a strip with the tabs on the left and the buttons on the right, then the tab. A tab is a table of groups with a pane for the selected row, or cards (`section_page` with only that tab's sections and without its list). The title bar's search filters the tab shown (`Page::has_title_search`). Sorting, searching and the arrow keys are pure logic in `argus-view-logic` (`desk_table.rs`). Localhost's tabs are Overview (`stack_table.rs`: state, tiles, servers), Projects (also `stack_table.rs`; Open in… sits on each row), Issues, Software and Config, which has the local domain (their keys in code stay `problems`, `versions` and `settings`). The state is a heading over the tiles (`desk_status`), not a pill beside the buttons, where it read as one of them. The pane goes under the table when the page is narrower than 860 px, and columns drop out one by one.
- **Logos:** servers show their program's logo (PHP, Apache, Nginx, MariaDB or MySQL; `Stack::database_kind` tells the last two apart), and sites the framework or language they are built with (`haskone_core::frameworks::detect`: Laravel, WordPress, Symfony, Drupal, CodeIgniter, Node.js, Python, PHP, HTML), from the files in the site folder. The logos are Simple Icons files in `resources/logos/` (sources and terms in its README), drawn in each brand's colour. A colour that would not show on the theme keeps its hue and is made lighter or darker until it reaches 3:1 contrast (`frontend/logos.rs`). Workers and unknown sites show the interface's own icons. The AI status card in Settings shows the last client's logo when it is a known one.
- **Versions:** `haskone_core::versions` lists each catalog server's versions for this system, what is installed in `bin/`, which install runs (`in_use`: `home`, else the newest folder), and installs the catalog does not list. The command line's `versions` prints it and the host sends it with every poll (`DevStackView.services`, `commands/dev_versions.rs`), so the two always agree. **Install** starts `haskone-dev install <service> <version>` in the background like Start. The command line writes `run/install-<service>.json` (process ID, bytes done and total) every half second while it downloads, removes it when the install is done, and leaves the reason in it when the install fails. The host forgets a file whose process has ended without a reason, and the page bridges the moment before the first file appears (`nav.stack_installing`, 15 s). **Use** and **Remove** run the command line and wait for it; its words come back as a notice. Remove asks first, and the command line still refuses the version in use and any removal while the stack runs. The page takes only plain service and version names (letters, digits, `.`, `_`, `-`, `+`), so nothing it sends reads as an option. Code: `frontend/pages/stack_versions.rs`.
- **Projects:** the sites are the second group of Overview's table: logo, name, state, address with its PHP or app note, and a button that opens it. The pane has the folder, the PHP drop-down or app switch and the editor button. New project and the projects folder are in the group's heading.
- **PHP per site:** each site row has a drop-down: Default (the `[php]` one) and the PHP versions installed in `bin/php/`. The host tells each site which of them its `[sites.<name>] php` finds (`Stack::site_php_home`, matched against the versions list: `DevSite.php_version`), and whether it finds none (`php_missing`); a request matching no installed version is shown as a last choice, so the box says what the site asks for. A choice runs `haskone-dev use php <version> --site <name>`, or `use php default --site <name>`, which removes the setting and the section once empty (`stack::clear_setting`, comments kept). The command's words come back as a notice, including "Restart the stack to apply it" while it runs.
- **Editors:** **haskone Studio** is the house editor: Gui, built under haskone's name and look since 2026-12-25 (see [studio.md](studio.md)). `gui::usual_places` looks for it beside the program, in its own folder under `Programs` and, in a development build, in the Studio project beside this repository (see [studio.md](studio.md)), then for an installed Gui. No installer ships it; apps can download it on request. `[studio]` is the settings section, with `[gui]` still read (`serde` alias), and `studio <site>` the command, with `gui <site>` kept. `haskone_core::editors` finds haskone Studio and the usual editors where their installers put them (VS Code, Cursor, Windsurf, Google Antigravity in `Antigravity IDE` or `Antigravity` under `Programs`, VSCodium, Zed, PhpStorm with the newest `JetBrains\PhpStorm*` folder, Sublime Text, Notepad++ with `-openFoldersAsWorkspace`); `[editors.<id>] exe` moves one, and an unknown id with `name` adds one. `haskone-dev editors` lists them and `open <site> [--in <id>]` opens a site's folder (haskone Studio through `studio`). The host sends the list with every poll (`DevStackView.editors`; a few file checks). Each site card has **Open in** and the editor's name, with a menu of the others when more than one is found; the pick is the `siteEditor` preference, shared by every site, and an editor no longer found falls back to the first. Opening runs `haskone-dev open` in the background like Start, so its output is not shown. The menu shows each editor's logo (`logos::for_editor`; menu items take a `MenuLogo`, and a checked one then shows its check at the end of the row): the app's own mark for haskone Studio, Simple Icons logos for the others, and the code icon for VS Code, whose logo Simple Icons removed. Antigravity, which Simple Icons 16.41.0 does not have, shows its own program icon in full colour (`MenuLogo::Picture`, `logos::picture`: a 64 px PNG taken from `Antigravity IDE.exe`, decoded once). Code: `frontend/pages/stack_editors.rs`.
- **Types:** the page's data and requests (`DevStackView` and the rest, `DevStackTarget`, `DevVersionAction`) live in `src-gpui/src/dev_page.rs`, so `app_command` and `commands` need not use each other's types (the module-cycles check).
- **Settings:** `haskone_core::settings` reads and checks the HTTP and HTTPS ports of the web server in use (Apache unless only Nginx is on), the database port and `www`; `haskone-dev settings` shows them and `set <setting> <value>` writes one with `toml_edit`, refusing a port another entry of `Stack::ports` already has. The page's Settings section (`frontend/pages/stack_settings.rs`) offers the usual ports in drop-downs (a hand-set port is one more choice; HTTP and HTTPS choices are led by the protocol name so the two side by side tell themselves apart), **Change…** for the sites folder (the host's folder picker, then `set www`), the `stackAutostart` preference and the app's `SetAutostart` switch. The host checks a port request is a known setting and digits only (`commands/dev_settings.rs`). Starting with the app: on the first sample after launch, with the preference on, the desktop asks for the stack's state, then starts it when it is set up, has the command line and is at rest (`StackAutostart`).
- **Tray:** the quick panel shows a **Local server** row (`frontend/tray/stack.rs`) while `haskone-dev.exe` is found: state, a Start or Stop button that leaves the panel open, and a click to the Localhost page. While the panel shows, each sample asks for the stack's state (the Localhost page asks for itself). The native tray menu has a **Local server (state)** submenu read when the menu opens; Start and Stop call the host's commands directly, and the page link goes through a new `HostEvent::ShowLocalhost`.
- **Installer:** `scripts/build.mjs` builds `haskone-dev` with the app, and `scripts/bundle.mjs` passes it to the NSIS template (`CLIBINARYSRCPATH`), which installs it beside the app after the copy helper secured the folder. A running local server keeps the program open, so an existing one is renamed to `haskone-dev.exe.old` first (Windows allows renaming a running program) and deleted at the next install or uninstall. The update signature covers the whole installer. The portable download remains the app alone.
- **Dashboard:** `pages/stack_dash.rs`. Eight tiles over the servers (servers running, the stack's CPU and memory with curves and peaks, today's requests, issues, projects, database size, disk space; `desk_tiles` lays them out in one, two or four rows) and each running server's CPU curve, CPU, memory and up time. A server's figures are its supervisor-reported process plus its descendants from the app's own snapshot (a child must have started after its parent, so a reused PID adopts nothing); nothing more is sampled. The curves keep 60 points, one per snapshot while the page shows; the same snapshot seen again when the server list arrives updates the figures without adding a point. The figures from files come from `commands/dev_figures.rs`, on a thread of its own: requests from the access log (`haskone_core::web_log`, read from where the last look ended, at most every 5 seconds; the landing page's `/_haskone/` requests are left out) and sizes (`haskone_core::disk_use`, every 5 minutes).
- **PHP pool:** `pages/stack_pool.rs` folds numbered PHP workers into one server card (process count, port range, the most telling state, restarts and figures added up); the tiles count cards.
- **Install and trust from Problems:** a server with no install is a finding with an `install` action (`Action::Install`, catalog id in the JSON's `service`); the page offers the catalog's newest version and installs it like the Versions card. The trust finding's action is `Action::Trust`, which `diagnose --fix` carries out; the page shows it in the user's language and sends the command line's text back as `--expect`. A database not installed yet shows the MariaDB logo.
- **Stack folder and first run:** `haskone_core::location` decides the folder for the app and the command line alike (`HASKONE_DEV_ROOT`, a portable `haskone` folder beside the program, `stack-root.txt` in the app's data folder, the earlier `dev` folder), else suggests `D:\haskone` / `C:\haskone` / beside a portable copy. Before the first setup the Local server card offers **Set up** (`haskone-dev setup`: `init`, then the newest Apache, PHP, MariaDB, phpMyAdmin and Composer that are missing), **Other folder…**, and **Use Laragon** / **Use XAMPP** for folders `haskone_core::elsewhere` finds in `C:\` and `D:\`. Settings has **Server folder → Change…**.
- **XAMPP import:** `haskone_core::xampp` and `haskone-dev import-xampp`, sharing the Laragon import's checks, database copy and output.
- **phpMyAdmin and Composer:** catalog entries of kind `tool` (`catalog/phpmyadmin.toml`, `catalog/composer.toml`); a download that is not an archive (Composer's `composer.phar`) is copied as it is. `haskone_core::tools` finds the newest install and writes phpMyAdmin's `config.inc.php` (marked; a file without the mark is left alone) and `bin\php.cmd` / `bin\composer.cmd`. `Stack::sites()` adds phpMyAdmin as the site `phpmyadmin`; Apache lets a site root outside `www` through `<Directory />`. `setup` installs both; `haskone-dev composer …` runs Composer with the stack's PHP. The Versions cards show the tools without **Use**.
- **Node apps:** `haskone_core::apps` (detection from `package.json`, the command with port flags, free ports, the program) and `[sites.<name>] port` / `command`. Apps with a command run as `app-<site>` programs (shell, `PORT`, `BROWSER=none`, the stack's Node first on `PATH`, no ready port); the web servers proxy the site's hosts (Apache `ProxyPass … upgrade=websocket` with `mod_proxy_http`, Nginx `proxy_pass` with the `$connection_upgrade` map). Checks before a start: Node.js present (else an Install finding for the catalog's `node`), the port not the stack's own, another app's or busy. `haskone-dev app <site> [on|proxy|off]`; the site card's **Run with server** / **Don't run**. Framework logos: Next.js, Nuxt, Astro, Vite.
- **MySQL:** `catalog/mysql.toml` (8.4.13 and 9.7.4 from cdn.mysql.com, with the archive folder as mirror). Oracle publishes only MD5 sums and GPG signatures, so each SHA-256 was taken from a ZIP whose signature checked out against the MySQL Release Engineering key and whose MD5 matched. MariaDB and MySQL share `bin/database/`: each Versions card lists only its own installs (`versions::list`), `database` still finds MariaDB, and the runtime already told them apart (`mysqld --initialize-insecure`, `data/mysql`). The Versions cards take their logo through `logos::for_service`, which gives Node.js its logo.
- **Landing page, second round:** a System / Light / Dark switch (`landing/theme.js` sets `data-theme` in the head before the first paint, from the browser's saved pick or the system, and follows system changes; colours ease over on a change), curves across the full width with a flat start as in the app, the tab marker staying on Overview when the page is too short to scroll, and the brand (`haskone-brand`: name, logo as mark and tab icon, tagline, homepage and repository when set, upstream credit).
- **FreeLLMAPI in the catalog:** `catalog/freellmapi.toml` (0.16.84, the portable Windows ZIP; SHA-256 from the release's SHA256SUMS.txt, matched against the download), kind `ai`. Its release is an Electron tray app with the server bundled as `resources/app.asar/build/server.mjs`; `haskone_core::freellmapi` writes `etc/freellmapi/run.mjs`, which imports that bundle and calls its `startServer` (database in `data/freellmapi`, 127.0.0.1, the `[freellmapi] port`, default 31415, and stops if the server picked another port), and the supervisor runs `FreeLLMAPI.exe` with `ELECTRON_RUN_AS_NODE=1`: no window, no tray, no updater. It runs while installed and `[freellmapi] enabled`; its port joins the stack's port checks. The AI routing section then finds it on its own.
- **Branding and layout, third round:** the AI router is shown as "{product} AI" (`catalog::ai_router_name`, from `haskone-brand`) and the brand's logo; its program is `ai` (log `ai.log`). Since 2026-12-25 the upstream name is shown nowhere: the section in `haskone.toml` is `[ai]` (`[freellmapi]` is still read) and the command line takes `ai`; only the download address, the program's file name, the folders and the source code keep it. The landing page names the projects folder once (plain text in the Local server card), and its theme control is one button that cycles System → Light → Dark with the current icon. In the app the empty Projects card no longer repeats the path (it is in Settings, and it used to assume `<server folder>\www`), the Local server card's buttons take colour only where they can act (Start in the accent while stopped; Stop in the danger colour and **Open in browser** in the accent while running), and the landing page's Dashboard button is in the accent.
- **AI routing on the landing page:** `haskone_core::ai` asks 127.0.0.1 for FreeLLMAPI (its page on 3001 or 31415, since its API needs a key), Ollama (`/api/version`, `/api/tags` on 11434) and LM Studio (`/v1/models` on 1234), with 300 ms to connect and a second to answer. `start` runs it on a thread every 10 seconds and adds an `ai` list to `status.json`; the page shows a row per gateway with Copy API address and Dashboard. Tested with stand-in servers on those ports.
- **AI page (2026-12-25):** AI left the Localhost page for a page of its own (`Page::Ai`, Ctrl+7; Settings has Ctrl+0 and About no digit), and AI access moved there from Settings, which keeps a card that leads to it. `frontend/pages/ai.rs` lays out Overview, Activity (`ai_activity.rs`, figures in `ai_load.rs`), Models and Tools (`stack_ai.rs`) and Access to this PC (`ai_access.rs`). The core tells programs (`ai_programs`), services (`ai_services`, matched with `haskone_platform::cached_addresses`, a cache-only `DnsQuery_W`), sessions (`ai_sessions`) and use (`ai_usage`); `commands::dev_ai_activity` looks on its own thread every 10 seconds while the page polls, the router's figures every minute. **Pause all AI** writes `data/ai-paused.json` (`ai_pause`), which remembers whether AI access was on; `haskone-dev start` runs the AI servers under a supervisor of their own and stops or starts them within a fifth of a second of the marker changing. A stack started before this version ignores the marker until it is restarted. Step files: `ai-page`, `ai-access`. Pausing a running stack has not been tested for real yet. The page is called **Intelligence** in the interface since 2026-12-25 (`Page::Ai` and `"ai"` stay in code and preferences). What was "Access to this PC" is **PC checks**, the last part of the Tools tab, described by what it is good for: answering questions about the PC from haskone's history. Agent sessions show tokens (`haskone_core::ai_tokens`): each session file is read once, at most 256 MB per look, and then only what was added; counts are kept in memory only.
- **Intelligence Overview (2026-12-25):** laid out as the Performance page (`frontend/pages/ai_live.rs`): the programs in a rail with small charts, the selected one's CPU, GPU and memory beside it. It uses the same live charts (`chart_view`, moved by the chart layer, now also on `Page::Ai`), whose samples come from `ai_load` through keys `ai:<program>:<measure>`; nothing more is collected. The page's icon is a brain instead of a robot.
- **hask (2026-12-25):** AI access is called hask (the brand's `aiName`): "Access to this PC" sounded alarming and "Ask haskone" like a chatbot. It is also the MCP server's name in new client setups. It gained `get_local_server`, `check_local_server` and `read_local_server_log` (`argus_app::automation::local_server`, filled by `src-gpui/src/automation_server.rs`); the pipe's protocol went from 1 to 2.
- **hask is the chat (2026-12-25):** the chat with a model took the name hask, and what AI apps may read of the PC is now **PC insights**; new client setups name the MCP server after the program (`haskone`), and setups under `hask` keep working. Coloured buttons are a light wash with an edge (`theme::Tint`) in place of a solid face with a glow, and the actions of the Localhost and Intelligence pages have icons.
- **hask's screen (2026-12-25):** the message box is one card with a growing text area (`TextareaState`, `submit_on_enter`), the model picker and Send. The picker (`pages/ai_chat_models.rs`) replaces the plain list in the page's strip: search, a choice by cost, and one entry per model with all its providers. `DevChatStep::Retry` asks the last question again.
- **Free and paid models (2026-12-25):** the Models tab filters by All, Free and Paid (`ai_router::Cost`), and a model whose provider offers both is in both. The rule goes by the provider, not by the user's account. Models run on volunteers' computers (AI Horde) are in a group of their own, because the volunteers can read the messages. A paid endpoint of the user's own (an OpenAI or Anthropic address) is still added on the router's dashboard, not in the app.
- **Logs in the app (2026-12-25):** the Overview tab has a log panel under the servers (`frontend/pages/stack_logs.rs`). `argus_app::automation::log_look` merges the logs by the time each server writes, joins stack traces to their entry, and cleans every line as for AI clients. It reads the last 512 KB of a log, and only of one that changed.
- **Landing page, fourth round (2026-12-25):** laid out like the app's pages: a tab track with icons (Overview, Projects, Servers, Intelligence, Tools), a status heading in place of the Local server card, the app's eight tiles with the local domain instead of issues, and tables for servers and gateways. Servers go by their names (`names_json`), not their programs' (`apache`, `ai-studio`). The figures from files moved from the app to `haskone_core::figures`, which `haskone-cli/src/live.rs` also reads on a thread of its own; `status.json` carries them as `files`, with `domain` (`https`, `http` or null) saying which address the projects show. To look at the page without a stack, run the ignored test `landing::tests::writes_a_preview` with `HASKONE_LANDING_PREVIEW` set to a folder.
- **Settings, Components and About (2026-12-25):** Settings has a **Localhost** section (start with the app, and the way to the Config tab) and an **Intelligence** section (the switch of PC insights and **Pause all AI**, `settings/localhost.rs` and `settings/ai.rs`) in place of the "AI access" card that only led elsewhere. Components no longer lists the unbuilt "Crow's nest". About has the product's own tagline, and the copied diagnostic information says how the local server and AI stand. The MCP bridge's message is now "PC insights is turned off". The setup guide introduces the three parts of the product and its last step points to Localhost. The "star on GitHub" setting shows only when the brand has a repository address.
- **Addresses (2026-12-25):** links to the local server and the projects have no final slash, and show the local domain once it is active.
- **Local AI and Tools (2026-12-25, replaces the AI cards):** the Local AI tab (`frontend/pages/ai_local.rs`) is for local models only, and took over what people used the Local AI Hub for: suggestions with where each fits (`haskone_core::model_library`), a Hugging Face search, load, unload, cancel and remove (`commands::dev_ai_models`), and the user's own GGUF files (`[llamacpp] models_dir`, else the models of an earlier `[ai_studio]` folder, passed as `--models-dir`). The stack ran Portable AI Studio for its image and voice models until 2026-12-25; the section is now only read (`stack::RetiredStudio`), and a running copy is no longer detected. `haskone_core::local_runners` finds Ollama, LM Studio, Jan, GPT4All and KoboldCpp installed but closed and the models they keep, on `dev_ai`'s background look; `DevStackTarget::Runner` opens one with normal privileges, looked up again by its id. The router and the installed tools are one table (`ai_tools.rs`). Loading or downloading a model through the app, and the detection of a really installed Ollama or LM Studio, have not been tested for real.
- **Projects added while the stack runs:** the web server's configuration ends with a catch-all host: Apache `ServerAlias *.localhost` with `VirtualDocumentRoot "<www>/%-2"` (`mod_vhost_alias`, now loaded), Nginx a regex `server_name` capturing `project` with `root <www>/$project`, both with the default PHP pool and HTTP only. Named hosts are matched first (Apache by order, Nginx because regex names come last), so a folder added since the start answers at `<folder>.localhost` instead of falling to `localhost`'s landing page, and an unknown name now gets a 404. The next start writes its own host. `start` compares `Stack::project_names` every 2 seconds; on a change it calls `Stack::refresh_landing` (installs looked up again, best effort) and `status.json` carries `projects`; the page holds the names it shows in `#projects[data-names]` and reloads once per change (`sessionStorage` guard against a loop when the page cannot be written).
- **Landing footer and glowing buttons:** the footer's "Based on Argus" is replaced by the brand's homepage as its domain (`landing::domain`; nothing while `homepage` is empty) and Source. The app's coloured buttons on the Localhost page (Start, Stop, Open in browser, Set up, Dashboard, Install) carried a soft halo in their own colour until 2026-12-25, when a light wash replaced it (see **hask is the chat**); the landing page's followed the same day.
- **The router's pages in the app (2026-12-25):** Chat, Models, Keys and Usage (`pages/ai_{chat,router,models,keys,usage}.rs`) read and change FreeLLMAPI through its own local API. `haskone_core::ai_router` signs in on the loopback address as the dashboard does (`POST /api/auth/desktop-session`), so no password or key is stored; `commands::dev_ai_router` keeps the readings while a page shows and never logs a key. `ai_chat.rs` streams `/v1/messages`; `ai_usage.rs` reads the counts and `argus-view-logic::usage_bars` fills the empty hours and days. `ai_router/providers.tsv` lists each provider's key page. Keys carry the brand: at launch `freellmapi/brand.js` adds a temporary trigger to the settings table, so that a unified key FreeLLMAPI makes (`freellmapi-…`) is stored as `sk-<brand>-…`; existing keys are left alone. Check: `tools/window-probe/steps/ai-router.json`.
- **Branded AI dashboard:** `freellmapi::brand_dashboard` copies FreeLLMAPI's `client-dist` into `etc/freellmapi/client` (again only when the source stamp `.haskone-source` changes), sets the title and favicon from `haskone-brand`, and adds `haskone-brand.js` and `haskone-brand.css` as external files, since its server's CSP allows only `'self'` scripts. The script renames the visible name, swaps the header dot for the logo and adds a system/light/dark switch that drives the dashboard's own `theme` key and `.dark` class; the launcher points `clientDist` at the copy, falling back to the original.
- **Landing page links:** project, tool and footer links open in a new tab (`target="_blank" rel="noopener"`; the section tabs stay in the page), and each project's addresses say what they are on hover: the `.localhost` domain works without setup, the `.test` name needs `haskone-dev hosts`, and `localhost/<name>` is the folder under localhost.
- **Development builds start a copy of the command line:** `dev_cli::served_cli` copies `target/debug/haskone-dev.exe` to `target/debug/served/` and starts the stack from the copy, so the dev watcher can rebuild the command line while the stack runs (before, the running supervisor locked the file and every rebuild failed until the stack stopped). The copy keeps the file name the run state checks. Installed and portable copies run the program beside the app, as before.
- **AI tools and .test names:** `haskone_core::ai_tools` finds the AI coding tools and assistant apps installed (a fixed list matched by command name on `PATH`, `%APPDATA%\npm` and `~/.local/bin`, versions from the npm package beside the command or Claude Code's native `versions` folder, the Claude app in `%LOCALAPPDATA%\AnthropicClaude`, the ChatGPT Store package by its folder). `commands::dev_ai` does this on the same background look as the gateways and sends `DevStackView::ai_tools` without paths; `DevStackTarget::ToolSettings(id)` looks the folder up again, so the page can only open folders the search found. `DevStackView::test_names` compares the hosts file with what `haskone-dev hosts` would write (`hosts::apply`), and the **.test names** card's **Turn on** sends `AppCommand::DevStackHosts`, which runs that command; its own UAC step (`run_elevated`) asks for approval, and the button is dimmed while the request waits.
- **Connect AI tools:** `haskone_core::ai_connect` edits a tool's own settings in place (`serde_json` with `preserve_order`, `toml_edit`, a marked YAML block) and keeps the replaced values in `data/ai-connections.json`. The unified key comes from FreeLLMAPI's `/api/auth/desktop-session` (its server sets `FREEAPI_DESKTOP=1` itself; loopback and a local Host header only), then `/api/settings/api-key`, and the session is logged out; the key is never logged. Checked live against the test stack's router: the key opens `/v1/models` and a wrong one gets 401. Not yet tested against the real tools.
- **Local domain:** `domain` in `haskone.toml` (`sites::DOMAINS`: test, internal, home.arpa), set with `haskone-dev set domain` or the Localhost page's picker. New authorities permit `localhost` plus every domain; `Authority::load_for` retires one whose name constraints lack the chosen domain (`ssl/retired/ca-<time>/ca.crt`, key deleted) and `untrust` removes retired ones that are still trusted. Checked live on the test stack: after `set domain internal` and a restart, `hello.internal` answered over HTTP and over HTTPS validated against the new authority.
- **Custom local domain and HTTPS (2026-12-24):** `sites::valid_domain` also takes a custom domain of up to three labels whose last label is not a delegated top-level domain (IANA's list in `tlds.txt`) nor `local`, `localhost`, `onion`, `arpa`, `example` or `invalid`; the hosts check (`hosts::allowed`) uses the same rule. A new authority also permits a custom domain (`Authority::load_for`), and `Authority::existing` reads the current one without making one. The Local domain card (`frontend/pages/stack_domain.rs`) gained **Custom…** with a text box, **Turn on HTTPS** (port 443), **Trust certificate** (`haskone-dev trust`, via `DevStackTrust`) and the `DevStackView::https_trusted` state; project cards show the local-domain address once the hosts file lists it and, with HTTPS on, the authority is trusted. Checked live on the test stack: `.dev` was refused; with `acme`, `hello.acme` answered over HTTP and over HTTPS validated against a new authority whose constraints add `acme`. Not tried for real: Trust certificate from the app (it changes the user's root store; it is the user's press).
- **Compact versions:** each Versions card shows its versions as one wrapping row of compact controls instead of a row each.
- **Folder buttons:** the Local server card's **Folder** is now **Server folder** (it always opened the stack folder, not the projects). The Projects section opens the projects folder (`DevStackTarget::Projects`): **Open projects folder** on the empty card, or on a card above the projects that counts them. A project's own Folder button and this one use the folder the settings name (`Stack::www`), so a projects folder outside the server folder opens too; before, the host joined `www` to the server folder.
- **Projects:** the page's Sites section, its rail entry, the tile and the Settings texts say Projects in all 14 languages; the command line and `haskone.toml` keep "sites".
- **Live landing page:** each program's job object reports processor time and working sets (`ProcessGroup::usage`, Windows `QueryInformationJobObject`); the supervisor samples it every second into `Status` (`cpuMs`, `memory`, `since`), and `start` writes `etc/landing/status.json` every 2 seconds with CPU as a share of the machine (`haskone-cli/src/live.rs`; log paths left out). The page (`landing/page.css`, `landing/page.js`) mirrors the Localhost page's overview: tabs with the sliding indicator, the Local server card, four tiles with curves and peaks, server rows grouped by PHP pool with curves, figures and state pills.
- **Landing page:** `haskone_core::landing` writes `etc/landing/index.html` on every start: the sites with their three addresses and framework logos, phpMyAdmin, and the servers' versions, with the app's theme colours, type, radius and motion (light and dark, reduced motion respected). Apache (`Alias` plus `DirectoryIndex` in `<LocationMatch "^/$">`) and Nginx (`location ^~ /_haskone/`, `location = /` with a last absolute `index`) fall back to it only for `/`. The start page that earlier versions wrote into an empty `www` is removed when it is unchanged. The Local server card has an **Open** button for `http://localhost`.
- **Rail:** a page too short to scroll marked its last section as current (the marker line used the end-of-page position); `SectionRail::follow` now treats it as at its top.
- **Check:** `tools/window-probe/steps/stack-page.json` (light, dark, empty and narrow states with mock data; the Versions section with an install under way, a failed install and a server that is off; site cards with their own PHP, the default one and one that is not installed, and the drop-down open; the Settings section with hand-set ports and its database port drop-down open; the dashboard tiles and server figures after three fed samples).

### M5 checks

| Check | Result |
| --- | --- |
| Mock states (running with a port conflict, dark theme, not set up without the command line, narrow window) | Rendered as expected; no text-audit errors |
| Live run on the `target/m3/dl` test stack: open the page, press **Start**, then **Stop** | Stopped → Starting → Running, with all four servers' ports and PIDs → Stopped. MariaDB logged "Shutdown complete". No window took the focus |
| Versions, mock data (light and dark) | PHP downloading at 41 % with its other Install buttons waiting, Use available, Remove greyed out while the stack runs with a note; MariaDB's failed install with its reason and Install available again; Nginx shown as off. No text-audit errors |
| MySQL, live on `target/m3/dl` | `install mysql 8.4.13` passed the SHA-256 check and unpacked beside MariaDB; after `use mysql 8.4.13` the first start created `data/mysql` (root with no password) and all servers were ready within a second. The `mysql` client created and read a table; a PHP 8.3 page read it through mysqli and PDO over HTTP and HTTPS (root uses `caching_sha2_password`); phpMyAdmin signed in and showed "8.4.13 - MySQL Community Server" with the table; the landing page named MySQL 8.4.13 with live figures. MySQL listened on 127.0.0.1 only, with no X protocol port. On Windows `mysqld` runs a monitor process with the server as its child; both are in the job object. `stop` ended with "Shutdown complete" and no `mysqld` left. `versions database` lists MariaDB and MySQL each with only their own installs |
| FreeLLMAPI, live on `target/m3/dl` | `install freellmapi` passed the SHA-256 check. On start, `FreeLLMAPI.exe` ran as Node on the launcher and was ready on 127.0.0.1:31415 within a second: it created its database and encryption key in `data/freellmapi`, seeded its models, generated the unified key without logging it, turned on its no-key providers and synced its catalog from api.freellmapi.co. One process, no window or tray, about 100 MB. The dashboard signed itself in; `/v1/models` without the key answered 401. The landing page showed it as a server with figures and in AI routing with Dashboard. `stop` left no process. It notes that it leaves the permissions of `data/freellmapi` alone because the launcher, not it, created the folder |
| Versions, live on `target/m3/dl` (read only) | The cards match `haskone-dev versions`: Apache 2.4.72, PHP 8.3.38 and MariaDB 12.3.4 in use, Nginx 1.30.9 installed and off |
| `remove nginx 1.30.9`, `install nginx 1.30.9` (archive reused from `downloads/`), then the same install again | Removed and reinstalled with the SHA-256 checked; the progress file is gone after the install. The repeated install failed with "already installed" and left that reason in `run/install-nginx.json`; the next successful install cleared it |
| PHP per site, mock data | contoso-shop shows PHP 8.3.38, fabrikam-blog "Default (PHP 8.4.29)", northwind-legacy "PHP 7.4 is not installed"; open, the list has Default, 8.4.29 and 8.3.38. No text-audit errors |
| `use php 8.3 --site hello`, then `use php default --site hello` on `target/m3/dl` | `[sites.hello] php = "bin/php/php-8.3.38"` written, then removed with its section: the file was byte for byte as before. `default` for a site that does not exist is refused |
| Settings section, mock data | HTTP 8080 and HTTPS 8443, a hand-set database port 13307 shown as a fourth choice, the sites folder with **Change…**, both switches. No text-audit errors. The empty page's rail marks Overview, not its last section |
| `set` on a copy of `target/m3/dl/haskone.toml` | `http-port 8081` and `https-port 0` written; `database-port 8081` refused as Apache's port; `https-port nope` and an unknown setting refused; the file restored byte for byte afterwards |
| Dashboard, mock data with three fed samples (light and dark) | Tiles: 2 of 4 running, CPU 4.5 % and memory 65.6 MB with curves and peaks, up time and 3 sites; php-8.4 and database cards with curves, CPU, memory and up time; the failed and restarting servers without figures. No text-audit errors |
| PHP pool, Install and trust, mock data | One `php` card (3 processes, ports 9100–9102, summed figures and curve); MariaDB not installed with **Install MariaDB 12.3.4**; PHP not installed showing "Installing…" while PHP downloads; the trust action in plain words with **Do it**. No text-audit errors |
| First run, mock data | Not set up with the command line: **Set up** (accent), **Other folder…**, **Use Laragon** and **Use XAMPP**, folder `D:\haskone`; without it the buttons are dimmed. Settings shows **Server folder** with **Change…** dimmed while the stack runs. No text-audit errors |
| `setup` on `target/m3/dl`, `import-laragon D:\laragon --data skip` into `target/m5/lara` | `setup`: everything installed, nothing done. Import: servers run in place, 34 sites and one Procfile worker read; the Laragon folder unchanged; the test folder removed afterwards |
| Full app library tests, with the history sampler test that timed out on 2026-12-21 | 628 passed, 18 ignored; the sampler test passes alone in under 2 s, so its earlier failure was the machine short of memory |
| phpMyAdmin and Composer, live on `target/m3/dl` | `setup` installed phpMyAdmin 5.2.3 (15.7 MB) and Composer 2.11.4 (3.7 MB) with their SHA-256 checked. `haskone-dev composer --version` and `bin\composer.cmd --version` ran Composer 2.11.4 on the stack's PHP 8.3.38. After **start**, `phpmyadmin.localhost:18082` showed the sign-in form and signed in as root to MariaDB 12.3.4 |
| Landing page, live on `target/m3/dl` | `localhost:18082/` returned the landing page (Apache 2.4.72, PHP 8.3.38, MariaDB 12.3.4, phpMyAdmin, the `hello` site); `localhost:18082/hello/` still served the folder. Rendered with headless Edge in light and dark with 10 mock sites: logos, chips and filter as designed. Nginx's rules are covered by a template test only |
| Node app, live on `target/m3/dl` | `app nodeapp on` found `npm start` and wrote port 3100. After **start**, `nodeapp.localhost:18082/some/path?x=1` and `https://nodeapp.localhost:18445/` reached the app with the original host and `X-Forwarded-Proto`; a WebSocket handshake through Apache returned 101. `app-nodeapp` showed in `status` and stopped with the stack. Run with the system's Node; the catalog's Node download was not run |
| Live landing page, live on `target/m3/dl` | `status.json` every 2 s with each server's CPU, memory (the Node app's 134 MB covers cmd, npm and node) and start time. Headless Edge, light and dark: tiles 4 of 4 running, CPU, 347 MB, up time; database, php (2 processes), apache and the app with curves and Running pills |
| Antivirus | With AVG on, starting the hidden `haskone-dev.exe` (unsigned, from `target/`) brought AVG's own window to the front. The test probe stopped the run as a focus violation. With AVG off, nothing appeared. Shipped builds need `haskone-dev.exe` signed together with the app |

Not checked yet: the Versions buttons and the site PHP drop-down clicked in a live window (their command lines were run directly instead), an install that downloads from the internet from the window, the **Do it** buttons against a real conflict from the window, the Folder, Logs, Open and Open in… buttons (they open other programs on the desktop), and an elevated app starting the stack through `argus_app::tasks`.

Small changes made during these checks: the supervisor's notes in the server logs now carry `UTC` after their time (`[<time> UTC supervisor] ...`), because the servers' own lines beside them use local time. The diagnosis reads both forms. A stack folder given in `HASKONE_DEV_ROOT` with forward slashes is shown with backslashes.

## Next

- Run `hosts` and `trust` by hand once, or in a lab VM.
- Check M4 on a test machine with IIS, Skype and XAMPP installed.
- Compile the installer with NSIS once (not installed on the dev machine), then install it on a VM: `haskone-dev.exe` beside the app, replaced while the local server runs, and removed on uninstall.
- Click through the Settings section and the tray entries in a live window.
- Press **Set up** in a live window on a machine without servers (downloads about 170 MB), and **Use XAMPP** against a real XAMPP folder.
- The landing page under Nginx in a live run.
- Press **Do it** on the trust problem once by hand (it shows Windows' certificate confirmation), and **Install** from a problem card in a live window.
- Watch the dashboard against a live stack under load (a site hit with requests) to confirm Apache's child processes are counted.
- Requests per minute and per-site activity from the access logs.
