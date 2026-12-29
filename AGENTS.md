# Guidance for Future Agents

Rommate is a desktop client for [Romm](https://romm.app/). The `romm` submodule
provides the primary UI; keep Rommate focused on desktop integrations.

## Scope and existing work

Before work, check `git status --short` and `git -C romm status --short`.
Treat existing changes as user work. Keep command output focused and use quiet
flags when available.

| Area | Source of truth |
| --- | --- |
| Tauri commands, native behavior, proxy | `src-tauri/` |
| Romm web UI | `romm/frontend/` |
| Tauri and frontend integration | Minimal desktop-specific changes in both |

Do not recreate ordinary Romm browsing or account features in Rommate.

## Desktop integration

- Use existing Tauri commands/services for native behavior. Keep frontend and
  Rust payloads in sync, and grant only the required capabilities in
  `src-tauri/capabilities/`.
- Preserve the login server-selection flow: the selected server is used by the
  Rust HTTP/resource proxy and the frontend Socket.IO connection.
- Keep credentials and tokens out of source control and logs; preserve normal
  Romm behavior in a browser.

## Romm submodule

For Rommate tasks, only `romm/frontend/` is in scope. Ignore every other path
inside the submodule unless the user explicitly asks to work there.

Only when editing `romm/`, read `romm/AGENTS.md`; also read
`romm/frontend/AGENTS.md` before frontend UI work. Use
`rommate/romm-upstream-master-combined` for Romm development. The submodule has
its own history: commit its changes there, then update the parent pin when
appropriate. Never silently move the pin or use `git submodule update --remote`.
See [docs/ROMM_SUBMODULE.md](docs/ROMM_SUBMODULE.md) for branch and update
procedures.

## Diff review

- Start with `git diff --stat -- <paths>`, then review only relevant files with
  `git diff --color=never --unified=2 -- <paths>`. Finish with
  `git diff --check -- <paths>`.
- For Romm changes, the parent diff shows only the submodule pin:
  `git diff --submodule=short -- romm`. Review content with
  `git -C romm diff --stat -- <paths>` and
  `git -C romm diff --color=never --unified=2 -- <paths>`.
- `git diff` omits untracked files. Check `git status --short` and read new
  files directly. Avoid dumping full lockfile or generated-file diffs unless
  needed.

## Verification

Run only the relevant checks. For frontend changes, typecheck once and run the
focused affected test file(s); do not also run the full test suite by default.
For Rust changes, format-check and compile once after edits:

```sh
npm --silent run typecheck --prefix romm/frontend
npm --silent run test:agent --prefix romm/frontend -- <affected-test-file> --silent
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo check --quiet --manifest-path src-tauri/Cargo.toml
```

For cross-boundary changes, run both relevant check groups, then run
`npm run tauri dev` and verify the affected desktop behavior. Report checks
that could not be run and required server/OS setup.

## Shell and token budget

- Use the narrowest command and inspect only relevant files.
- Run targeted checks once, after edits are complete. Do not repeat an unchanged
  successful check.
- Prefer quiet flags and compact diffs. Avoid broad listings, full lockfile
  diffs, coverage, and full test suites unless needed.
- For noisy commands, capture output and show a concise summary or failure
  tail, preserving the exit status and errors.
- Report which checks ran or were skipped; do not hide failures to save tokens.
