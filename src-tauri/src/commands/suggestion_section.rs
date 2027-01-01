use tauri::AppHandle;

use crate::{
    enums::error::Error,
    models::simple_rom::{SimpleRom, SimpleSuggestionSection},
    models::suggestion_section::SuggestionSection,
    services::suggestion_section::SuggestionSectionService,
};

#[tauri::command]
pub async fn command_get_sections(app_handle: AppHandle) -> Result<Vec<SuggestionSection>, Error> {
    SuggestionSectionService::get_sections(&app_handle).await
}

#[tauri::command]
pub async fn command_get_random_section(
    app_handle: AppHandle,
    excluded_kinds: Vec<String>,
) -> Result<Option<SimpleSuggestionSection>, Error> {
    Ok(
        SuggestionSectionService::get_random_section(&app_handle, &excluded_kinds)
            .await?
            .map(|section| SimpleSuggestionSection {
                items: section.items.into_iter().map(SimpleRom::from).collect(),
                title: section.title,
                kind: section.kind,
            }),
    )
}
