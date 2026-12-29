# Agent notes for the installer

The rules in the repository root apply (including the ban on running packaged installers on the dev machine and the handling of Git Bash argument rewriting).

- Install and uninstall verification relies on the silent tests in `release.yml` and real tests on a VM. The branch logic of the uninstall hook can be verified by compiling, with NSIS `makensis`, a test package in which the service registry keys and the Program Files path are replaced; write the output only to a temporary directory.
- The installer hooks (`windows/installer-hooks.nsh`) cannot read the JSON catalogs: the prompt text is maintained in each language's `locales/<language tag>/installer.json`, NSIS `LangString`s are generated at packaging time, and the hooks reference UI text keys through the `ARGUS_TEXT` macro.
