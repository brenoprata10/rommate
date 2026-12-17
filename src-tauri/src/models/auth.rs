use serde::Serialize;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistentLogoutState {
    pub had_token: bool,
    pub had_session: bool,
}
