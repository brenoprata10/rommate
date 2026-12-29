---
name: rommate-version-bump
description: Use whenever the user asks to bump, set, or synchronize Rommate's app version, including release-preparation requests such as "bump to 0.3.2." Keep the root npm, Tauri, and Rust package metadata aligned, update the desktop About-version test fixture when needed, and verify the focused checks without changing the Romm submodule pin.
compatibility: Requires Git, Node.js/npm, Rust/Cargo, and the Rommate repository with its initialized Romm submodule.
---

# Bump the Rommate app version

Change Rommate's app version consistently across its manifests. This is a
metadata task, not authorization to create a release, tag or publish artifacts.

## 1. Inspect repository state

From the repository root, check both worktrees before editing:

```sh
git status --short
git -C romm status --short
```

Treat existing changes as user work. Do not overwrite, stage, commit, stash, or
discard them. Do not move the `romm` submodule pin. For any edits under
`romm/`, first read `romm/AGENTS.md`; before frontend edits, also read
`romm/frontend/AGENTS.md`. Only work in `romm/frontend/` inside the submodule.

If the requested target version is missing or ambiguous, inspect the current
app version and ask before choosing a target. Validate the requested value as a
version; do not guess a release type or change unrelated version strings.

## 2. Update the app manifests

For the requested target, synchronize the app-level version in:

- `package.json`
- `package-lock.json` (top-level `version` and the root package entry only)
- `src-tauri/tauri.conf.json`
- `src-tauri/Cargo.toml`
- `src-tauri/Cargo.lock` (the `rommate` package entry only)

Change only the app's own version fields. Lockfiles contain many dependency
versions that may coincidentally match the old app version; leave those alone.
Avoid `npm version`, which can run lifecycle scripts and create a Git tag.

The desktop About dialog test may pin the displayed app version. Inspect
`romm/frontend/src/components/Dialogs/AboutDialog.test.ts`; if its mocked
version and expected display are now stale, update those values to the target.
Do not modify other Romm frontend code for a version-only request.

Do not automatically edit changelogs, documentation examples, release
workflows, updater endpoints, signing keys, or Git tags. Make those changes only
if the user specifically requests them.

## 3. Review and verify

Review focused diffs and whitespace in each changed worktree:

```sh
git diff --stat -- <changed-root-paths>
git diff --color=never --unified=2 -- <changed-root-paths>
git diff --check -- <changed-root-paths>

git -C romm diff --stat -- <changed-frontend-paths>
git -C romm diff --color=never --unified=2 -- <changed-frontend-paths>
git -C romm diff --check -- <changed-frontend-paths>
```

Use only the commands relevant to the paths actually changed. For the standard
version bump, run the focused checks once:

```sh
npm --silent run typecheck --prefix romm/frontend
npm --silent run test:agent --prefix romm/frontend -- src/components/Dialogs/AboutDialog.test.ts --silent
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo check --quiet --manifest-path src-tauri/Cargo.toml
```

If the About dialog test was not changed, the focused test may be omitted.
Version metadata alone does not change runtime behavior, so do not launch the
full desktop app just to verify the version strings. If additional runtime
behavior was changed, follow the repository's cross-boundary verification
guidance, including running the desktop app when feasible.

Finally, check `git status --short` in both worktrees. Confirm only the intended
version metadata and any necessary About dialog test values changed. Report the
target version, the files updated, checks run or skipped, and any warnings or
environment blockers. Do not commit, tag, or publish unless asked.
