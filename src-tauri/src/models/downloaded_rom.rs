use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadedRom {
    pub platform_slug: String,
    pub file_name: String,
    pub is_directory: bool,
    pub installed_at_ms: Option<u64>,
}
