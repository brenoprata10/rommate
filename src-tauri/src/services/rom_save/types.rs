use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalSaveFile {
    pub file_name: String,
    pub bytes: Vec<u8>,
    pub updated_at: DateTime<Utc>,
    pub screenshot_bytes: Option<Vec<u8>>,
}
