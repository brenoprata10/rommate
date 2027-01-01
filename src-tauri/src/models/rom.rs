use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use super::{
    hasheous::HasheousMetadata, igdb::IgdbMetadata, launchbox::LaunchBoxMetadata,
    retroachievements::RetroAchievementsMetadata, screen_scrapper::ScreenScrapperMetadata,
};

#[derive(Serialize, Deserialize)]
#[serde(rename_all(serialize = "camelCase"))]
pub struct Rom {
    pub id: i32,
    igdb_id: Option<u64>,
    sgdb_id: Option<u64>,
    moby_id: Option<u64>,
    ss_id: Option<u64>,
    ra_id: Option<u64>,
    launchbox_id: Option<u64>,
    hasheous_id: Option<u64>,
    tgdb_id: Option<u64>,
    platform_id: u16,
    pub platform_slug: String,
    pub platform_fs_slug: String,
    platform_custom_name: Option<String>,
    platform_display_name: String,
    pub fs_name: String,
    fs_name_no_tags: String,
    pub fs_name_no_ext: String,
    fs_extension: String,
    fs_path: String,
    pub fs_size_bytes: u64,
    pub name: Option<String>,
    slug: Option<String>,
    summary: Option<String>,
    alternative_names: Vec<String>,
    youtube_video_id: Option<String>,
    pub metadatum: RomMetadatum,
    pub save_target: Option<String>,
    igdb_metadata: Option<IgdbMetadata>,
    ss_metadata: Option<ScreenScrapperMetadata>,
    launchbox_metadata: Option<LaunchBoxMetadata>,
    hasheous_metadata: Option<HasheousMetadata>,
    path_cover_small: Option<String>,
    path_cover_large: Option<String>,
    url_cover: Option<String>,
    has_manual: bool,
    path_manual: Option<String>,
    url_manual: Option<String>,
    is_unidentified: bool,
    is_identified: bool,
    revision: Option<String>,
    regions: Vec<String>,
    languages: Vec<String>,
    tags: Vec<String>,
    crc_hash: Option<String>,
    md5_hash: Option<String>,
    sha1_hash: Option<String>,
    multi: Option<bool>,
    files: Vec<RomFile>,
    full_path: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    missing_from_fs: bool,
    #[serde(default, skip_serializing)]
    has_multiple_files: bool,
    #[serde(default, skip_serializing)]
    has_file_on_disk: bool,
    merged_ra_metadata: Option<RetroAchievementsMetadata>,
    merged_screenshots: Option<Vec<String>>,
    siblings: Option<Vec<RomSiblings>>,
    rom_user: RomUser,
    pub user_saves: Option<Vec<RomUserSave>>,
    user_states: Option<Vec<RomUserState>>,
    user_screenshots: Option<Vec<RomUserScreenshot>>,
    all_user_notes: Option<Vec<RomUserNote>>,
    user_collections: Option<Vec<RomUserCollection>>,
}

impl Rom {
    pub fn has_file_on_disk(&self) -> bool {
        self.has_file_on_disk
    }

    pub fn has_multiple_files(&self) -> bool {
        self.has_multiple_files
    }

    pub fn download_file_name(&self) -> String {
        download_file_name(&self.fs_name, self.files.len() > 1)
    }
}

fn download_file_name(fs_name: &str, has_multiple_files: bool) -> String {
    if has_multiple_files {
        format!("{fs_name}.zip")
    } else {
        fs_name.to_string()
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all(serialize = "camelCase"))]
struct RomUserNote {
    id: i32,
    user_id: i32,
    username: String,
    content: Option<String>,
    title: String,
    is_public: bool,
    created_at: Option<DateTime<Utc>>,
    updated_at: Option<DateTime<Utc>>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all(serialize = "camelCase"))]
struct RomUserCollection {
    name: String,
    description: Option<String>,
    rom_ids: Option<Vec<u32>>,
    rom_count: Option<u32>,
    path_cover_small: Option<String>,
    path_cover_large: Option<String>,
    path_covers_small: Option<Vec<String>>,
    path_covers_large: Option<Vec<String>>,
    is_public: Option<bool>,
    is_favorite: Option<bool>,
    is_virtual: Option<bool>,
    is_smart: Option<bool>,
    created_at: Option<DateTime<Utc>>,
    updated_at: Option<DateTime<Utc>>,
    id: u16,
    url_cover: Option<String>,
    user_id: Option<i32>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all(serialize = "camelCase"))]
pub struct RomUserSave {
    pub id: u32,
    rom_id: u32,
    user_id: u32,
    pub file_name: String,
    pub file_name_no_tags: String,
    file_name_no_ext: String,
    pub file_extension: String,
    file_path: String,
    file_size_bytes: u64,
    full_path: String,
    download_path: String,
    missing_from_fs: bool,
    created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    emulator: Option<String>,
    screenshot: Option<RomUserScreenshot>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all(serialize = "camelCase"))]
struct RomUserScreenshot {
    id: u32,
    rom_id: u32,
    user_id: u32,
    file_name: String,
    file_name_no_tags: String,
    file_name_no_ext: String,
    file_extension: String,
    file_path: String,
    file_size_bytes: u64,
    full_path: String,
    download_path: String,
    missing_from_fs: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all(serialize = "camelCase"))]
struct RomUserState {
    id: u64,
    rom_id: u64,
    user_id: u64,
    file_name: String,
    file_name_no_tags: String,
    file_name_no_ext: String,
    file_extension: String,
    file_path: String,
    file_size_bytes: u64,
    full_path: String,
    download_path: String,
    missing_from_fs: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    emulator: String,
    screenshot: Option<RomUserScreenshot>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all(serialize = "camelCase"))]
struct RomUser {
    id: i32,
    user_id: i32,
    rom_id: i32,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    last_played: Option<DateTime<Utc>>,
    note_raw_markdown: Option<String>,
    note_is_public: Option<bool>,
    is_main_sibling: bool,
    backlogged: bool,
    now_playing: bool,
    hidden: bool,
    rating: i8,
    difficulty: u8,
    completion: u8,
    status: Option<RomUserStatus>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum RomUserStatus {
    Incomplete,
    Finished,
    #[serde(rename = "completed_100")]
    Completed100,
    Retired,
    #[serde(rename = "never_playing")]
    NeverPlaying,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all(serialize = "camelCase"))]
struct RomSiblings {
    id: u64,
    name: String,
    fs_name_no_tags: String,
    fs_name_no_ext: String,
    sort_comparator: String,
}

#[derive(Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum RomFileCategory {
    Dlc,
    Hack,
    Manual,
    Patch,
    Update,
    Mod,
    Game,
    Demo,
    Translation,
    Prototype,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all(serialize = "camelCase"))]
struct RomFile {
    id: u32,
    rom_id: u32,
    file_name: String,
    file_path: String,
    file_size_bytes: u64,
    full_path: String,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    last_modified: DateTime<Utc>,
    crc_hash: Option<String>,
    md5_hash: Option<String>,
    sha1_hash: Option<String>,
    category: Option<RomFileCategory>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all(serialize = "camelCase"))]
pub struct RomMetadatum {
    rom_id: u64,
    pub genres: Vec<String>,
    franchises: Vec<String>,
    collections: Vec<String>,
    pub companies: Vec<String>,
    game_modes: Vec<String>,
    age_ratings: Vec<String>,
    first_release_date: Option<u64>,
    average_rating: Option<f32>,
}

#[cfg(test)]
mod tests {
    use super::{download_file_name, Rom};

    #[test]
    fn names_multi_file_downloads_as_zip_archives() {
        assert_eq!(download_file_name("game", true), "game.zip");
    }

    #[test]
    fn keeps_single_file_download_names_unchanged() {
        assert_eq!(download_file_name("game.sfc", false), "game.sfc");
    }

    #[test]
    fn rom_deserializes_nullable_display_fields() {
        let rom = serde_json::from_str::<Rom>(
            r#"{
            "id": 7,
            "igdb_id": null,
            "sgdb_id": null,
            "moby_id": null,
            "ss_id": null,
            "ra_id": null,
            "launchbox_id": null,
            "hasheous_id": null,
            "tgdb_id": null,
            "platform_id": 1,
            "platform_slug": "psp",
            "platform_fs_slug": "psp",
            "platform_custom_name": null,
            "platform_display_name": "PSP",
            "fs_name": "game.iso",
            "fs_name_no_tags": "game",
            "fs_name_no_ext": "game",
            "fs_extension": "iso",
            "fs_path": "",
            "fs_size_bytes": 2048,
            "name": null,
            "slug": null,
            "summary": null,
            "alternative_names": [],
            "youtube_video_id": null,
            "metadatum": {
                "rom_id": 7,
                "genres": [],
                "franchises": [],
                "collections": [],
                "companies": [],
                "game_modes": [],
                "age_ratings": [],
                "first_release_date": null,
                "average_rating": null
            },
            "save_target": "GZ2E",
            "igdb_metadata": null,
            "ss_metadata": null,
            "launchbox_metadata": null,
            "hasheous_metadata": null,
            "path_cover_small": null,
            "path_cover_large": null,
            "url_cover": null,
            "has_manual": false,
            "path_manual": null,
            "url_manual": null,
            "is_unidentified": true,
            "is_identified": false,
            "revision": null,
            "regions": [],
            "languages": [],
            "tags": [],
            "crc_hash": null,
            "md5_hash": null,
            "sha1_hash": null,
            "multi": null,
            "files": [],
            "full_path": "psp/game.iso",
            "created_at": "2025-01-01T00:00:00Z",
            "updated_at": "2025-01-01T00:00:00Z",
            "missing_from_fs": false,
            "has_multiple_files": false,
            "has_file_on_disk": true,
            "merged_ra_metadata": null,
            "merged_screenshots": null,
            "siblings": null,
            "rom_user": {
                "id": 1,
                "user_id": 1,
                "rom_id": 7,
                "created_at": "2025-01-01T00:00:00Z",
                "updated_at": "2025-01-01T00:00:00Z",
                "last_played": null,
                "note_raw_markdown": null,
                "note_is_public": null,
                "is_main_sibling": false,
                "backlogged": false,
                "now_playing": false,
                "hidden": false,
                "rating": 0,
                "difficulty": 0,
                "completion": 0,
                "status": null
            },
            "user_saves": null,
            "user_states": null,
            "user_screenshots": null,
            "all_user_notes": null,
            "user_collections": null
        }"#,
        )
        .unwrap();

        assert_eq!(rom.name, None);
        assert_eq!(rom.platform_custom_name, None);
        assert_eq!(rom.save_target.as_deref(), Some("GZ2E"));
        assert_eq!(rom.path_cover_small, None);
        assert_eq!(rom.path_cover_large, None);
        assert_eq!(rom.revision, None);
        assert!(rom.has_file_on_disk());
        assert!(!rom.has_multiple_files());
    }
}
