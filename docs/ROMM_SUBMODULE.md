# Updating the Romm Submodule

Use this workflow to base Rommate's editable Romm submodule on an official
stable Romm release. It creates a normal branch at the release tag, so you can
continue making and committing changes without modifying the upstream tag.

## Choose a stable release

Choose the latest non-prerelease release from
[Romm's GitHub Releases](https://github.com/rommapp/romm/releases). Copy its
tag, for example `vX.Y.Z`.

Before switching, check that the release contains the frontend capabilities
your Rommate branch needs. Stable releases can lag behind work on upstream
`master`; for example, Rommate's current v2-based frontend may not be present
in a stable tag. Stop and confirm with the project owner before accepting that
kind of downgrade.

## Create a working branch

From the Rommate repository root, run:

```sh
npm run romm:release-branch -- vX.Y.Z
```

Replace `vX.Y.Z` with the tag you selected.

The command:

1. Verifies that the `romm` submodule is initialized and has no uncommitted
   changes.
2. Adds an `upstream` remote for `https://github.com/rommapp/romm.git` if one
   does not already exist.
3. Fetches the requested tag from `upstream`.
4. Creates and checks out `rommate/romm-<TAG>` at that release.

It stops if the branch already exists. Choose another branch name manually or
inspect the existing branch before proceeding. The command does not cherry-pick
fork commits automatically.

## Port Rommate-specific changes

The release-based branch may not contain Rommate's integration changes. Review
the commits on the existing fork branch and compare the relevant files with
the release:

```sh
git -C romm log --oneline vX.Y.Z..master
git -C romm diff vX.Y.Z..master -- frontend/src/services frontend/vite.config.js
```

Cherry-pick or reapply only the changes that are still needed, resolving
conflicts as appropriate. Run the app with `npm run tauri dev` and verify
login, API/resource requests, and Socket.IO behavior before publishing the new
pin.

## Push and update Rommate's pin

Commit your changes on the new submodule branch and push it to the Rommate Romm
fork:

```sh
git -C romm push -u origin rommate/vX.Y.Z
```

Then, from the Rommate repository root, commit and push the new submodule
revision:

```sh
git add romm
git commit -m "chore: update Romm submodule to vX.Y.Z"
git push origin rewrite-frontend
```

The parent repository records the submodule commit hash, not the branch name.
Push the submodule commit first so a fresh clone can fetch that hash.

Do not use `git submodule update --remote` for this workflow. It follows the
configured branch (currently `master`), rather than selecting a stable release
and creating an editable branch from it.

## Use upstream master for unreleased frontend work

If a required Romm feature is only on upstream `master`, use it explicitly
instead of selecting an older release tag. From the Rommate repository root:

```sh
git -C romm status --short
git -C romm switch rommate/romm-upstream-master-combined
git -C romm fetch upstream master
git -C romm merge upstream/master
```

Do not use plain `git pull` here: the combined branch tracks the Rommate fork,
while this update must come from official `upstream/master`. Keep the fork's
`master` unchanged.

## Current canonical combined branch

Use `rommate/romm-upstream-master-combined` inside `romm/` for ongoing RomM
development. It tracks
`origin/rommate/romm-upstream-master-combined` on the Rommate fork. Do not use
the submodule's `master` or the earlier integration branches as work branches.

The combined branch includes the histories from:

- `master`
- `rommate/romm-upstream-master`
- `rommate/fix-socketio-websocket`
- official `upstream/master`

At the 2026-12-21 handoff, the submodule tip is `ee9bd4ec9`, based on official
upstream `ac20b0010`. Parent commit `3656e32` points to that submodule tip. The
branch has been pushed. The original branches were left intact; do not delete
them unless the user asks. `rommate/romm-upstream-master-2026-12-21` is an
intermediate branch that lacks the Socket.IO fix; use the combined branch
instead.

### Desktop integration to preserve

- Server selection is Tauri-only. Persist the selected target, restore it
  before initial API requests, and reload after first selection.
- In Tauri, route HTTP API and resource requests through the local Rust proxy
  on port `5080`, targeting the selected RomM server.
- Route Socket.IO through the selected-server proxy using WebSocket transport.
  The Rust proxy tunnels WebSockets at `/ws/socket.io`; verify the proxy and
  session behavior before changing transport.
- Preserve native downloads, RetroArch save/state sync, the desktop updater,
  and normal browser RomM behavior.

### Checks and publishing

The active upstream frontend is under `romm/frontend/src`; read the current
Romm repository and frontend instructions before editing it. Use Node 26 per
`romm/frontend/.nvmrc` and run the relevant checks:

```sh
npm ci --prefix romm/frontend
npm run typecheck --prefix romm/frontend
npm run test --prefix romm/frontend
npm run build --prefix romm/frontend
```

For locale changes, also run:

```sh
python3 romm/frontend/src/locales/check_i18n_locales.py
python3 romm/frontend/src/locales/check_i18n_sorted.py
```

When publishing, push the submodule branch first, then update, commit, and push
the parent `romm` gitlink. Do not commit, push, or delete branches unless the
user asks.
