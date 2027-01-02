use serde::{Deserialize, Serialize};
use std::{fs::create_dir_all, sync::Mutex};
use tauri::{ipc::Channel, AppHandle, Manager, State};
use tokio_util::sync::CancellationToken;

use crate::{
    enums::{download_event::DownloadEvent, error::Error},
    models::{collection::RomCollection, rom::Rom},
    romm::romm_http::RommHttp,
    AppState,
};

use super::{
    app_settings::AppSettingsService,
    downloader::{DownloadControl, DownloaderService},
};

#[derive(Serialize, Deserialize)]
pub struct RomPayload {
    pub total: u32,
    pub limit: u32,
    pub offset: u32,
    pub items: Vec<Rom>,
}

#[derive(Serialize, Deserialize)]
pub struct RomPagination {
    pub limit: u32,
    pub offset: u32,
}

pub struct RomService {}

impl RomService {
    pub fn get_roms_url_with_pagination(pagination: RomPagination) -> String {
        format!(
            "/api/roms?limit={}&offset={}",
            pagination.limit, pagination.offset
        )
    }

    pub async fn get_roms(
        app_handle: &AppHandle,
        pagination: RomPagination,
        search_term: Option<String>,
    ) -> Result<RomPayload, Error> {
        let mut url = RomService::get_roms_url_with_pagination(pagination);
        if let Some(search_term) = search_term {
            url.push_str(format!("&search_term={search_term}").as_str());
        };
        let response = RommHttp::get(app_handle, url.as_str())?.send().await?;

        let roms = response.json::<RomPayload>().await?;

        Ok(roms)
    }

    pub async fn get_recently_played(app_handle: &AppHandle) -> Result<RomPayload, Error> {
        let response = RommHttp::get(
            app_handle,
            "/api/roms?order_by=last_played&order_dir=desc&limit=15&with_char_index=false",
        )?
        .send()
        .await?;

        let roms = response.json::<RomPayload>().await?;

        Ok(roms)
    }

    pub async fn get_recently_added(app_handle: &AppHandle) -> Result<RomPayload, Error> {
        let response = RommHttp::get(
            app_handle,
            "/api/roms?order_by=id&order_dir=desc&limit=25&with_char_index=false",
        )?
        .send()
        .await?;

        let roms = response.json::<RomPayload>().await?;

        Ok(roms)
    }

    pub async fn get_rom_by_id(app_handle: &AppHandle, id: i32) -> Result<Rom, Error> {
        let response = RommHttp::get(app_handle, &format!("/api/roms/{}", id))?
            .send()
            .await?;

        let rom = response.json::<Rom>().await?;

        Ok(rom)
    }

    pub async fn get_roms_by_collection_id(
        app_handle: &AppHandle,
        id: String,
        collection_type: RomCollection,
        pagination: RomPagination,
    ) -> Result<RomPayload, Error> {
        let collection_param = match collection_type {
            RomCollection::Smart => "smart_collection_id",
            RomCollection::Virtual => "virtual_collection_id",
            RomCollection::Default => "collection_id",
        };

        let url = RomService::get_roms_url_with_pagination(pagination);
        let response = RommHttp::get(app_handle, &format!("{url}&{collection_param}={id}"))?
            .send()
            .await?;

        let roms = response.json::<RomPayload>().await?;

        Ok(roms)
    }

    pub async fn get_roms_by_platform_id(
        app_handle: &AppHandle,
        id: String,
        pagination: RomPagination,
    ) -> Result<RomPayload, Error> {
        let url = RomService::get_roms_url_with_pagination(pagination);
        let response = RommHttp::get(app_handle, &format!("{url}&platform_ids={id}"))?
            .send()
            .await?;

        let roms = response.json::<RomPayload>().await?;

        Ok(roms)
    }

    pub async fn get_roms_by_genres(
        app_handle: &AppHandle,
        genres: Vec<String>,
        pagination: RomPagination,
    ) -> Result<RomPayload, Error> {
        let url = RomService::get_roms_url_with_pagination(pagination);
        let genre_params = genres
            .iter()
            .map(|genre| format!("genres={}", genre))
            .collect::<Vec<String>>()
            .join("&");

        let response = RommHttp::get(app_handle, &format!("{url}&{genre_params}"))?
            .send()
            .await?;

        let roms = response.json::<RomPayload>().await?;

        Ok(roms)
    }

    pub async fn get_roms_by_company(
        app_handle: &AppHandle,
        company: String,
        pagination: RomPagination,
    ) -> Result<RomPayload, Error> {
        let url = RomService::get_roms_url_with_pagination(pagination);
        let response = RommHttp::get(app_handle, &format!("{url}&companies={company}"))?
            .send()
            .await?;

        let roms = response.json::<RomPayload>().await?;

        Ok(roms)
    }

    pub async fn get_verified_roms(
        app_handle: &AppHandle,
        pagination: RomPagination,
    ) -> Result<RomPayload, Error> {
        let url = RomService::get_roms_url_with_pagination(pagination);
        let response = RommHttp::get(app_handle, &format!("{url}&verified=true"))?
            .send()
            .await?;

        let roms = response.json::<RomPayload>().await?;

        Ok(roms)
    }

    pub async fn get_favorite_roms(
        app_handle: &AppHandle,
        pagination: RomPagination,
    ) -> Result<RomPayload, Error> {
        let url = RomService::get_roms_url_with_pagination(pagination);
        let response = RommHttp::get(app_handle, &format!("{url}&favorite=true"))?
            .send()
            .await?;

        let roms = response.json::<RomPayload>().await?;

        Ok(roms)
    }

    pub async fn get_retroachievement_roms(
        app_handle: &AppHandle,
        pagination: RomPagination,
    ) -> Result<RomPayload, Error> {
        let url = RomService::get_roms_url_with_pagination(pagination);
        let response = RommHttp::get(app_handle, &format!("{url}&has_ra=true"))?
            .send()
            .await?;

        let roms = response.json::<RomPayload>().await?;

        Ok(roms)
    }

    pub async fn download_rom(
        app_handle: &AppHandle,
        state: State<'_, Mutex<AppState>>,
        id: String,
        rom_id: i32,
        on_event: Channel<DownloadEvent>,
    ) -> Result<(), Error> {
        let cancellation_token = CancellationToken::new();
        let (finished_sender, finished_receiver) = tokio::sync::watch::channel(false);
        {
            let mut app_state = state.lock().unwrap();
            if app_state.downloads.contains_key(&id) {
                return Err(Error::InternalServer(
                    "A download with this ID is already active.".to_string(),
                ));
            }
            app_state.downloads.insert(
                id.clone(),
                DownloadControl {
                    cancellation_token: cancellation_token.clone(),
                    finished: finished_receiver,
                },
            );
        }

        let _ = on_event.send(DownloadEvent::Waiting { id: id.clone() });
        let task_app_handle = app_handle.clone();
        tauri::async_runtime::spawn(async move {
            let result = Self::download_rom_task(
                &task_app_handle,
                id.clone(),
                rom_id,
                on_event.clone(),
                cancellation_token,
            )
            .await;

            match result {
                Ok(()) => {
                    let _ = on_event.send(DownloadEvent::Finished { id: id.clone() });
                }
                Err(Error::DownloadCancelled(_)) => {
                    let _ = on_event.send(DownloadEvent::Cancelled { id: id.clone() });
                }
                Err(_) => {
                    let _ = on_event.send(DownloadEvent::Failed { id: id.clone() });
                }
            }

            if let Some(state) = task_app_handle.try_state::<Mutex<AppState>>() {
                state.lock().unwrap().downloads.remove(&id);
            }
            let _ = finished_sender.send(true);
        });

        Ok(())
    }

    async fn download_rom_task(
        app_handle: &AppHandle,
        id: String,
        rom_id: i32,
        on_event: Channel<DownloadEvent>,
        cancellation_token: CancellationToken,
    ) -> Result<(), Error> {
        let rom = tokio::select! {
            _ = cancellation_token.cancelled() => {
                return Err(Error::DownloadCancelled(id));
            }
            rom = Self::get_rom_by_id(app_handle, rom_id) => rom?,
        };
        let content_length = rom.fs_size_bytes;
        let file_url = format!("/api/roms/{}/content/{}", rom.id, rom.fs_name);
        let file_directory = format!(
            "{}/{}",
            AppSettingsService::get_roms_dir()?.display(),
            rom.platform_fs_slug
        );
        let file_path = format!("{file_directory}/{}", rom.download_file_name());

        // Create directory path if it does not exist
        create_dir_all(&file_directory)?;

        let request = RommHttp::get(app_handle, &file_url)?;
        let response = tokio::select! {
            _ = cancellation_token.cancelled() => {
                return Err(Error::DownloadCancelled(id));
            }
            response = request.send() => response?.error_for_status()?,
        };
        let content_length = response
            .content_length()
            .filter(|length| *length > 0)
            .unwrap_or(content_length);

        DownloaderService::with_stream(
            id,
            response,
            file_path,
            content_length,
            on_event,
            cancellation_token,
        )
        .await
    }
}
