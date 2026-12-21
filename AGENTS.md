# Guidance for Future Agents

## Project direction

Rommate is a third-party desktop client for [Romm](https://romm.app/). The
project is moving away from maintaining a separate, full-featured React UI.
The Romm web frontend, checked out as the `romm` Git submodule, is now the
primary application UI. Rommate should focus on capabilities that benefit from
desktop integration and cannot be provided well by the web app alone.

Before starting work, inspect the current changes in both repositories:

```sh
git status --short
git -C romm status --short
```

Treat existing changes as user work. Do not discard or overwrite them.
When running shell commands, use their quiet mode whenever available to keep
output concise; retain errors and diagnostics needed to verify the result.

## Where to make changes

- **Tauri shell and native behavior:** `src-tauri/`. Rust commands, services,
  models, and the local proxy are organized under `src-tauri/src/`.
- **Romm web UI or web behavior:** `romm/frontend/`. Prefer the upstream Romm
  implementation and patterns over rebuilding a feature in Rommate.
- **Integration between the two:** Keep the UI changes as small and
  desktop-specific as possible, and use Tauri APIs/commands for native
  behavior.

Examples of appropriate Rommate work include native file and download
handling, launching or communicating with desktop applications such as
RetroArch, notifications, OS integration, and desktop update behavior. Do not
recreate ordinary Romm browsing, library, or account features in a separate
Rommate frontend unless the project owner explicitly asks for that direction.

The root `package.json` keeps the Tauri CLI and Tauri API/plugin dependencies
for desktop integration. The Romm UI and its Vue dependencies belong to
`romm/frontend`. `src-tauri/tauri.conf.json` points Tauri at that submodule; use
the documented Tauri command to run the integrated app.

The app currently boots into Romm's login flow, where the user selects a Romm
server before signing in. The selected server target is used by the local Rust
proxy for HTTP/API and resource requests; the frontend's Socket.IO connection
also depends on the selected server URL. Preserve this flow when changing
authentication, proxying, or connection behavior.

## Romm submodule rules

`romm` is a separate repository pinned to a specific upstream commit. Read
`romm/AGENTS.md` and `romm/CLAUDE.md` before editing it. In particular, Romm's
active frontend is Vue 3 under `romm/frontend/src/`; also read
`romm/frontend/AGENTS.md` before UI changes. Follow the relevant Romm frontend
skill/instructions before making UI changes.

Use the canonical submodule branch `rommate/romm-upstream-master-combined` for
Romm development. It combines the user's three Rommate branches with official
Romm `upstream/master`. See [docs/ROMM_SUBMODULE.md](docs/ROMM_SUBMODULE.md)
for the branch history, update procedure, and desktop integration requirements.

Keep the submodule relationship intact:

1. Make and review frontend changes inside `romm/`.
2. Commit and push submodule changes in the Romm repository when appropriate.
3. Update and commit the resulting submodule revision in the Rommate repository.

A Rommate commit only records a submodule revision; it does not include
uncommitted files from inside `romm/`. Do not use `git submodule update
--remote` as routine setup or silently move the pin to upstream `master`.

## Desktop integration

- Prefer existing Tauri commands and Rust services for desktop-only behavior.
- Keep frontend and Rust command payloads in sync when changing their contract.
- Grant only the Tauri capabilities and permissions the feature needs. Review
  `src-tauri/capabilities/` when adding plugin or OS access.
- Keep server URLs, credentials, and tokens out of source control and logs.
- Preserve the Romm web app's normal server/API behavior while adding desktop
  integration.

## Verification

For a frontend change, run the relevant checks from `romm/frontend`, such as:

```sh
npm run typecheck --prefix romm/frontend
npm run test --prefix romm/frontend
npm run build --prefix romm/frontend
```

For a Rust change, run:

```sh
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo check --manifest-path src-tauri/Cargo.toml
```

For changes that cross the desktop/frontend boundary, run `npm run tauri dev`
from the repository root and verify the affected behavior in the desktop app.
Report checks that could not be run and any required Romm server or OS setup.
