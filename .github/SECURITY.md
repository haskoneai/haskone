# Security Policy

## Supported Versions

Security fixes ship in the latest stable release only. Pre-releases on the Beta channel receive the same fixes; older versions are not updated separately.

## Reporting a Vulnerability

Report vulnerabilities privately through GitHub's private vulnerability reporting on this repository (**Security → Report a vulnerability**). Do not open a public issue.

haskone is a fork of [Argus](https://github.com/Ray-lea/Argus). When a vulnerability is in code haskone has not changed, please also report it to Argus through its [private vulnerability reporting](https://github.com/Ray-lea/Argus/security/advisories/new), so its users get the fix too.

Include as much of the following as you can:

- the affected haskone version and Windows version (the version number `winver` shows);
- what an attacker needs, for example a standard user on the PC, another Windows account, or a low-integrity process;
- steps to reproduce or proof-of-concept code;
- the possible impact.

Reports are acknowledged and assessed as soon as possible. Please keep the report confidential until a fix is released; the security advisory then credits the reporter, if they wish.

## Areas of Focus

The following components cross a privilege boundary, and reports about them are handled first:

- **Privileged service** (`crates/argus-service`): runs as LocalSystem and performs a fixed set of administrative operations over a local named pipe for one authorized Windows account. Anything that lets an unauthorized account, a low-integrity process or another program use it to gain higher privileges, run arbitrary code or write arbitrary files is a vulnerability.
- **Task Manager replacement** (`crates/argus-service/src/taskmgr`): takes over launches of `taskmgr.exe` through the Image File Execution Options (IFEO) Debugger value, and installs the launcher and recovery programs in a protected folder.
- **Administrator maintenance helpers**: the helper programs the privileged service and the Task Manager replacement run with administrator rights when installing, updating and uninstalling.
- **In-app updates**: an installer must carry a signature matching the built-in public key, and the version number in the signature must match the update manifest. Anything that gets around this check is a vulnerability.
- **Dev stack** (`crates/haskone-core`, `crates/haskone-cli`): the hosts file helper runs with administrator approval and may change only its own marked block; the local certificate authority is limited to `.test` and `.localhost` names. Anything that lets these change other entries or certify other names is a vulnerability.
- **Installer and uninstaller** (`packaging/windows/installer-hooks.nsh`).

## Out of Scope

- Attacks that already require administrator rights or physical access.
- An authorized account using the privileged service for the administrative operations it is designed for (for example ending processes or controlling services). See [Privileged Service](../docs/architecture/privileged-service.md) for the scope and boundaries of authorization.
- The availability and privacy of third-party GitHub download proxies; a proxy cannot tamper with a signature-verified update, see [Proxies and signature verification](../docs/guide/settings/updates.md#proxies-and-signature-verification).
- Servers you supply to the dev stack (Apache, Nginx, PHP, MariaDB, MySQL): report their vulnerabilities to their projects.
