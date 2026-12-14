# Local Development Setup

Rommate is a Tauri desktop client for [Romm](https://romm.app/). The desktop
shell and native integrations live in this repository. The app UI is served
from the `romm/frontend` Git submodule.

## Requirements

- Git, with submodule support.
- Node.js 26 and npm 11.10 or newer. The RomM frontend package currently
  declares these engine requirements. The root `.nvmrc` selects Node 26.13.
- Rust stable and Cargo, installed using
  [rustup](https://www.rust-lang.org/tools/install).
- The platform-specific prerequisites for Tauri 2. Follow the
  [Tauri prerequisites guide](https://v2.tauri.app/start/prerequisites/) for
  your operating system (including WebView and native build dependencies).

## Clone and install

Clone the desired Rommate branch and initialize its pinned Romm submodule:

```sh
git clone --recurse-submodules https://github.com/brenoprata10/rommate.git
cd rommate
git checkout <branch>
git submodule update --init --recursive
```

If the repository was cloned without `--recurse-submodules`, the final
`git submodule` command checks out the exact Romm revision recorded by this
branch. Avoid `--remote` for normal setup: it can move the submodule to a newer
upstream commit than the branch expects.

For a reproducible setup on a second computer, all required changes made inside
`romm/` must first be committed to the Romm repository and the updated
submodule revision recorded in this repository. Uncommitted submodule changes
exist only in the original working copy.

Install JavaScript dependencies in both packages. Use `npm ci` to honor each
package's lockfile:

```sh
npm ci
npm ci --prefix romm/frontend
```

## Run the desktop app

From the repository root:

```sh
npm run tauri dev
```

Tauri starts the Romm frontend dev server at `http://localhost:3000` and opens
the desktop window. The first login prompts for the URL of a reachable Romm
server, then the usual Romm login credentials. This command does not start a
Romm backend; you need an existing Romm server to use the application.

The development frontend uses port `3000`. Its API, WebSocket, and Romm
resource requests are proxied through the Tauri Rust service on port `5080`.
Keep these ports available. The frontend proxy's backend port can be overridden
with `DEV_PORT` if the configuration is changed to match.

To produce a desktop build, run:

```sh
npm run tauri build
```

## Submodule workflow

`romm` is a separate Git repository. Changes made inside it are not included
when committing the Rommate repository; commit and push those changes in the
submodule first, then commit the updated submodule revision in Rommate.

Before changing the pinned revision, inspect both worktrees:

```sh
git status --short
git -C romm status --short
```

Do not update the submodule to upstream `master` just to get a fresh checkout.
The Rommate branch's recorded submodule revision is the reproducible version.

To base a modifiable Romm submodule branch on an official stable release, see
[Updating the Romm submodule](docs/ROMM_SUBMODULE.md).
