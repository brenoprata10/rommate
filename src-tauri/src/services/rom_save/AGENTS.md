# ROM Save Service Context

This module implements desktop-local save-file handling for Rommate. It is
separate from RomM cloud synchronization: the frontend coordinates cloud
operations and invokes the Tauri commands in `src-tauri/src/commands/rom_save.rs`
for local file reads, writes, and deletes.

## Structure

- `mod.rs` contains the `RomSaveService` facade. It loads the ROM from its ID,
  selects a backend, and delegates the operation. Keep this boundary
  platform-neutral.
- `backend.rs` defines the shared async `SaveBackend` contract and selects a
  backend from `Rom.platform_slug`. It uses `async-trait` because the factory
  returns a trait object. Write and delete requests use tagged target enums so
  each backend receives only the platform-specific data it needs.
- `platforms/srm.rs` is the default backend. It handles SRM saves under the
  platform save directory and the associated PNG screenshot under the platform
  state directory.
- `platforms/gamecube.rs` handles GameCube GCI files in Dolphin's memory-card
  directory.
- `platforms/wii.rs` archives and restores Dolphin Wii NAND save directories.
- `types.rs` defines the serialized `LocalSaveFile` response shared by all
  backends.
- `common.rs` contains filesystem helpers shared by platform implementations,
  including atomic writes and idempotent deletes.

## Existing behavior and invariants

- The public Tauri commands and their payloads are the integration boundary.
  Keep them in sync with their frontend callers. Do not add a separate
  platform argument: backend selection uses the ROM loaded from `rom_id`.
- Native reads return `NotFound` when no local save exists. The frontend maps
  that result to `null` for sync negotiation, where an empty local slot is
  valid.
- `gc` and `ngc` select the GameCube backend; `wii` selects the Wii backend.
  Every other platform currently falls back to SRM; this is intentional
  compatibility behavior.
- GameCube saves use `Rom.save_target` to find the matching GCI and choose a
  Dolphin region directory. The target must be a four-character
  alphanumeric identifier. Region mapping is E → USA, J → JAP, P/D/F/I/S →
  EUR, and K → KOR; unknown region codes fail safely.
- Preserve the original GCI filename when reading/restoring. Writes and
  explicit deletes must validate that the filename is a plain `.gci` filename
  containing the ROM's save target.
- GameCube files live under
  `~/Rommate/saves/ngc/User/GC/<region>/Card A/`. GameCube saves do not have an
  associated screenshot in this interface.
- Wii saves use the ROM's `save_target`, a relative pair of eight-character
  hexadecimal title IDs, under
  `~/Rommate/saves/wii/User/Wii/title/<save_target>/`, with both IDs normalized
  to lowercase. The directory contents are transferred as a `.zip`; restore
  rejects unsafe archive entries and stages extraction before
  replacing the directory.
- SRM paths continue to use `platform_fs_slug`; do not redirect SRM saves to
  the GameCube directory or change the default Rommate root here. SRM read,
  write, and delete operations use the `.srm` extension.

## Adding a backend

Add a platform implementation under `platforms/` and implement all
`SaveBackend` operations. Register its platform slug in `backend.rs` before
the default SRM case. Keep system-specific path rules and metadata validation
inside that implementation, and reuse `LocalSaveFile` for the common result.
Add tests for backend selection and the platform's path/filename rules.

For Rust changes, run:

```sh
cargo fmt --manifest-path src-tauri/Cargo.toml -- --check
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
```
