---
name: romm-submodule-release
description: Use whenever the user asks to update Rommate's `romm` submodule to official RomM `upstream/master`, newer upstream development, or the current v2 frontend. Work from official upstream/master rather than the fork's potentially stale origin/master, create an editable branch, preserve desktop integrations, and update the parent submodule pin without losing local work. Do not use this skill for stable release tags or exact versions.
compatibility: Requires Git, Node.js 26, npm, an initialized Rommate repository with the `romm` submodule, and access to the official RomM GitHub repository.
---

# Update Romm from upstream master

Use the official RomM `upstream/master` as the base for the editable submodule
branch. The fork's `origin/master` may be stale and may not contain the latest
frontend. Never move the fork's `master` branch to follow upstream.

## 1. Inspect both worktrees

From the Rommate repository root:

```sh
git status --short --branch
git -C romm status --short --branch
git -C romm remote -v
```

Preserve all existing user changes. If `romm` has modified or untracked files,
stop before switching branches and ask how the user wants those changes handled.
Do not reset, clean, stash, or commit them without permission. Root changes
outside the submodule can remain untouched.

Record the current submodule branch and commit. Ensure `upstream` points to
`https://github.com/rommapp/romm.git`; add it locally if missing. Fetch the
official branch and record its commit:

```sh
git -C romm fetch upstream master
git -C romm rev-parse upstream/master
```

## 2. Check the frontend and compatibility

Compare `upstream/master` with the current pinned frontend before switching.
Read the target revision's `frontend/AGENTS.md` and relevant frontend skills
before editing frontend code. Upstream has moved its active v2 implementation
into `frontend/src`; do not assume that absence of `frontend/src/v2` means v2
features are missing.

Review fork-only commits and required desktop behavior, especially server URL
selection, the local HTTP/resource proxy, and Socket.IO routing. Preserve those
features on the new base. Adapt them to upstream's current file layout and API;
do not blindly replay stale commits that may conflict with recent refactors.

## 3. Create an editable branch

If the working branch does not already exist, create it from the fetched
upstream commit without setting upstream as the push destination:

```sh
git -C romm switch --create --no-track rommate/romm-upstream-master upstream/master
```

If that branch already exists, inspect its status, commit, and relationship to
`upstream/master`. Do not overwrite it or force-reset it. Choose a new
descriptive branch name or ask how the existing branch should be handled.

## 4. Preserve desktop integration

Port only the Rommate-specific changes still needed. The current integration
uses these behaviors:

- Show Romm server selection only inside Tauri, persist the selected URL, and
  set the Rust proxy target through `/api/target`.
- Restore the target before the frontend's initial API requests. Reload after a
  first-time server selection so the Socket.IO singleton initializes with the
  saved server URL.
- In Tauri mode, send API and resource requests through the local proxy on port
  `5080`, and route Socket.IO to the selected server. Keep normal browser Romm
  behavior unchanged.
- Build the frontend with the target appropriate to Tauri's platform.

Keep Tauri-specific APIs declared in the frontend package that imports them.
Keep user-visible strings localized in every locale. The Romm frontend requires
Node 26; use its `.nvmrc` and package engine requirements rather than
overriding engine checks.

## 5. Verify and update the parent pointer

Run the integrated app and relevant frontend checks with Node 26:

```sh
npm ci --prefix romm/frontend
npm run typecheck --prefix romm/frontend
npm run build --prefix romm/frontend
npm run tauri dev
```

For locale changes, also run:

```sh
python3 romm/frontend/src/locales/check_i18n_locales.py
python3 romm/frontend/src/locales/check_i18n_sorted.py
```

Check both worktrees and review the parent gitlink:

```sh
git -C romm status --short --branch
git status --short --branch
git diff --submodule=log -- romm
```

Do not commit or push unless asked. If publishing is requested, push the new
submodule branch to the Rommate fork first. The root `.gitmodules` points to
that fork, so a fresh clone must be able to fetch the pinned submodule commit.
Then update and push the parent repository's `romm` pointer.

## Completion summary

Report the upstream/master commit, working branch, desktop changes preserved or
adapted, checks run, and any local or unpublished submodule changes. State
clearly if a Node 26 environment or reachable Romm server was unavailable.
