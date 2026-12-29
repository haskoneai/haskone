# The haskone Engine

The engine is the part of haskone that runs the local web stack and haskone AI. It has no task manager code in it, so it can be built and licensed on its own.

## What Belongs to the Engine

The engine is four crates.

| Crate | What it holds |
| --- | --- |
| `haskone-core` | The stack: servers, sites, versions, the AI router, sharing, the dashboard branding |
| `haskone-cli` | The `haskone-dev` command |
| `haskone-platform` | The operating-system layer: ports, file locks, the hosts file, the trust store, elevation |
| `haskone-brand` | The product's name, identifier and paths |

The app (`src-gpui`) and the task manager crates (`argus-core`, `argus-app`, `argus-service`, `argus-view-logic`) use the engine. The engine never uses them.

haskone Lite, the streamlined edition, is a separate repository (a Tauri app) that uses the engine crates by path from a checkout of this repository beside it. A change to an engine crate's public functions can therefore break haskone Lite's build too.

## The Boundary

`scripts/tests/engine-boundary.test.mjs` runs with `pnpm test` and fails when an engine crate:

- declares an `argus-*` dependency in its `Cargo.toml`;
- or names an `argus_*` crate in its source.

On Windows, `haskone-platform` answers its questions about other programs through its own `win32.rs`:

- who listens on a port (the IP Helper TCP and UDP tables, IPv4 and IPv6);
- who has a file open (the Restart Manager);
- the running services and their processes (the service manager);
- a process's executable;
- whether this process is elevated.

When the engine needs something the task manager already collects, write it in the engine for the engine's purpose. Do not import it from `argus-core` and do not copy its code.

## Moving the Engine Out

The engine stays in this repository while one product uses it. To give it a repository of its own, `git subtree split` on the four crate folders keeps their history. The full haskone would then depend on it as a git or registry dependency. License questions about the engine are recorded in [License notes](../project/LICENSES.md).
