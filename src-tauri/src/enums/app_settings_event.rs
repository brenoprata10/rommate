use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(tag = "event", rename_all = "camelCase")]
pub enum AppSettingsEvent {
    Moving {
        from: String,
        to: String,
    },
    Progress {
        completed_bytes: u64,
        total_bytes: u64,
    },
    Finished {
        path: String,
    },
}
