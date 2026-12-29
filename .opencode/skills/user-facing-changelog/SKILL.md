---
name: user-facing-changelog
description: Use whenever the user asks what changed between two commits, versions, or branches in Rommate and/or its RomM fork, or asks for release notes across a range. Accept two positional refs, START and END, resolve them carefully, inspect both repository histories and summarize only user-visible improvements, especially desktop-native features and quality-of-life changes. Exclude internal implementation and infrastructure work.
compatibility: Requires Git and access to the Rommate repository; if present, inspect its initialized `romm` submodule too.
---

# User-facing changelog between two refs

Compare a starting and ending revision and report the user-visible changes
introduced in that range. Prioritize desktop-native capabilities and practical
quality-of-life improvements. Do not turn this into a commit-by-commit log.

## Inputs

Accept exactly two positional references:

```text
/user-facing-changelog <START> <END>
```

Each value may be a commit/hash, version, tag, or branch. Examples:

- `/user-facing-changelog 0.3.1 main`
- `/user-facing-changelog app-v0.3.0 feature/native-downloads`
- `/user-facing-changelog a1b2c3d main`

If either endpoint is missing or cannot be resolved unambiguously, ask a
focused question before summarizing. Do not silently substitute `HEAD`, a tag,
or a guessed release boundary.

## Resolve the range

1. Check `git status --short` in the Rommate repository and in `romm/`. Treat
   working-tree changes as user work; never modify, stash, or discard them.
2. Resolve endpoints against the Rommate repository first. For versions, check
   exact tags first. If a version such as `0.3.1` has no tag, use the app
   version files and history to find the commit that introduced that version.
   State this mapping briefly in the response when it affects the boundary.
3. If the same short branch name or hash could refer to different commits in
   the parent and submodule, prefer the parent-repository ref and say so. Ask
   only when the user's intent remains ambiguous.
4. Compare the parent history with `START..END`. For a Rommate range, also read
   the `romm` gitlink at both endpoint commits using `git ls-tree`. Compare the
   submodule commits referenced by those gitlinks—not merely the submodule's
   current working-tree `HEAD`.
5. Confirm that the submodule endpoint commits are available locally and
   understand their ancestry. If the refs diverge, report the comparison as a
   reachability difference rather than implying a straight-line history. Do
   not fetch, switch branches, update the submodule, or move its pin just to
   produce the summary.
6. When the user supplies refs that resolve only inside `romm/`, summarize that
   submodule range and make the narrower scope clear.

Use existing local `upstream` refs, when available, to distinguish Rommate-fork
changes from official RomM changes merged during the range. Do not fetch
upstream automatically. If the local upstream history is missing or stale,
inspect the candidate commits and diffs carefully; avoid presenting upstream
work as the user's own, and note any material uncertainty.

## Select and verify changes

Read commit subjects to find candidates, then inspect the relevant diffs to
understand their actual user-visible effect. Combine related commits and
duplicate parent/submodule entries into one bullet. A gitlink update is not a
feature by itself; describe the frontend behavior it brought in.

Include:

- New or expanded desktop-native features: launching, downloads, local files,
  save/state handling, notifications, OS integration, updater behavior, and
  server-selection or authentication behavior that users experience.
- UI, browsing, and workflow improvements visible to users.
- Bug fixes and reliability improvements when they change or protect the
  user's experience.
- Deliberate removals or behavior changes that users will notice.

Exclude:

- Internal commands, APIs, modules, refactors, and abstractions unless they
  produce a clear user-visible result.
- Build, CI, packaging internals, dependency updates, test-only changes,
  developer instructions, and documentation-only changes.
- Changes that are already present at `START`, even if they are important
  features in the project overall.

If an earlier UI or behavior was replaced later in the range, label it as
historical or superseded instead of implying it is still in the current app.
Do not claim a capability is supported unless the diff or surrounding code
backs it up.

## Response format

Lead with a concise heading naming the requested range, then provide grouped
bullets. Use categories only as useful, typically:

### Desktop-native features and QoL
- ...

### Frontend and other user-facing improvements
- ...

Keep each bullet outcome-focused and understandable without commit messages.
Preserve useful specifics (for example, which emulator/core or save format),
but omit implementation details. Do not list every commit separately.

If a version endpoint was resolved to a version-bump commit rather than a tag,
say so in one short scope note. Mention uncommitted changes only as excluded
from the requested committed range when they could otherwise be mistaken for
part of the summary. If no user-facing changes were found, say that plainly.
