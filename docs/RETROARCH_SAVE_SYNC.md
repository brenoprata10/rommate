# RetroArch Save Sync

Rommate synchronizes local emulator saves with RomM before and after a native
game session. The frontend shares one cloud-sync flow and selects local save
handling by platform.

## Launch flow

1. The local-play action calls `playDownloadedRom()` in
   `romm/frontend/src/services/retroarch.ts`.
2. RomM's detailed ROM response is used to choose a RetroArch core. The current
   channel snapshot's core is preferred, followed by its emulator, the cloud
   autosave's emulator, and finally the platform's default core.
3. The same response provides the current save in the user's own channel. It is
   considered as a restore candidate only when its snapshot is newer than the
   autosave and it has different content.
4. `syncSaveAndPlay()` in `romm/frontend/src/services/saveSync.ts`
   registers this installation as a device and reads the local save using
   `command_read_local_save_file`.
5. If the channel save is newer than the local file, Rommate archives the local
   copy, downloads the channel save, writes it locally, and confirms the
   download to RomM. A matching local content hash is left untouched. A local
   save newer than the channel snapshot is also left untouched.
6. The normal device-sync negotiation then reconciles the local bytes with the
   server's `autosave` slot before RetroArch starts.

Channel saves with `slot: null` are manual/archive saves and are not paired by
device sync. The channel-current restore makes a newer snapshot available to
RetroArch without treating every archived save as an autosave.

## Device negotiation

The sync service sends the device ID, ROM ID, local save hash and timestamp,
selected emulator/core, and `restore_unlisted: true` to `/sync/negotiate`.
Negotiated operations are applied only to the ROM's `autosave` slot:

- **Upload:** send the local file and optional screenshot to RomM.
- **Download:** fetch the server save, write it locally, and confirm its hash.
- **Conflict:** keep the losing copy as an archive, then use the newer version.
- **Delete:** archive the local copy before removing it.
- **No-op:** leave the local file unchanged and ensure an unrepresented
  channel-linked save is represented in snapshot history.

The device-sync session is completed even if an operation or game launch fails.
If a server update races with the post-play upload, the client completes the
current session and negotiates again before reconciling the conflict.

## After RetroArch exits

Rommate reads the local save again. It uploads only when the save bytes or
screenshot changed during play. The upload is recorded against the same device
and sync session; a conflict preserves the local version before retrying
negotiation. After RetroArch exits, Rommate requests an incremental
RetroAchievements progression refresh for the signed-in user. A refresh failure
does not prevent save synchronization from completing. When enabled, the
completed session also includes play duration.

## Request and file paths

- Cloud metadata, negotiation, save downloads/uploads, and confirmations use
  RomM's shared Axios API client. In packaged Rommate, these requests go through
  the local Rust proxy at `127.0.0.1:5080`; the proxy forwards auth and handles
  CORS. The frontend development server uses Vite's proxy to the same Rust
  service.
- Local save reads, writes, and deletes use Tauri commands. Saves are stored
  under the root returned by `ConfigService` (currently `~/Rommate`). SRM saves
  use `saves/<platform_fs_slug>/`; GameCube GCI saves use
  `saves/ngc/User/GC/<region>/Card A/<filename>.gci`. The GameCube save target
  identifies the matching file and its title-ID region code selects the Dolphin
  directory. Wii saves use `saves/wii/User/Wii/title/<save_target>/`, with the
  metadata title IDs normalized to lowercase. The directory contents are sent
  to RomM as a ZIP named after the ROM; restores validate and
  unpack the ZIP into a staging directory before replacing that title's save
  directory.
- A channel save's `download_path` is fetched through the shared API client,
  then its bytes are written locally before the device negotiation and launch.

## Relevant code and tests

- `romm/frontend/src/services/retroarch.ts`: core and channel-save selection.
- `romm/frontend/src/services/saveSync.ts`: restore and launch orchestration,
  device negotiation, conflict decisions, post-play upload, and incremental
  RetroAchievements refresh.
- `romm/frontend/src/services/localSaveService.ts`: platform-specific local
  save adapters and Tauri file commands.
- `romm/frontend/src/services/localSaveService.test.ts`: platform-specific
  local-save command payloads.
- `romm/frontend/src/services/cloudSaveService.ts`: RomM save transfers,
  archival, channel restore, and snapshot promotion.
- `romm/frontend/src/services/saveSync.test.ts`: pre-launch restore,
  preservation of newer local saves, and device-sync behavior.
- `src-tauri/src/commands/rom_save.rs` and
  `src-tauri/src/services/rom_save/`: local save file commands and storage.
- `src-tauri/src/services/config.rs`: Rommate root and derived paths.

Run the focused frontend tests with:

```sh
npm run test --prefix romm/frontend -- src/services/saveSync.test.ts src/services/retroarch.test.ts
```
