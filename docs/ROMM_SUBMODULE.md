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
git -C romm fetch upstream master
git -C romm switch --create --no-track rommate/romm-upstream-master upstream/master
```

The fork's `master` remains unchanged, and the new branch will not default its
push destination to official upstream. Compare the fork's Rommate-specific
commits with the new base, port the required desktop integration, test it, and
push explicitly to the Rommate fork before updating the parent repository's
submodule pointer.
