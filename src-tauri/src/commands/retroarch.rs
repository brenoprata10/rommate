use tauri::AppHandle;

use crate::{
    enums::error::Error,
    services::retroarch::{RetroarchCore, RetroarchRunner, RetroarchService},
};

#[tauri::command]
pub async fn command_play_retroarch_game(
    app_handle: AppHandle,
    runner: Option<RetroarchRunner>,
    core: RetroarchCore,
    rom_path: String,
    rom_id: i32,
    platform_path: String,
) -> Result<(), Error> {
    let runner = match runner {
        Some(runner) => runner,
        None => RetroarchRunner::current()?,
    };
    let config = RetroarchService::new(runner, core, rom_path, rom_id, platform_path);
    config.play(&app_handle).await
}
