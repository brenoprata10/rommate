use reqwest::Method;
use tauri::State;

use crate::{
    credentials::{self, PersistentCredential},
    enums::error::Error,
    models::auth::PersistentLogoutState,
    proxy::ProxyAppState,
};

#[tauri::command]
pub fn command_store_persistent_login(
    state: State<'_, ProxyAppState>,
    token_id: i64,
    token: String,
) -> Result<(), String> {
    if token_id <= 0 || !token.starts_with("rmm_") {
        return Err("Invalid RomM client token".to_string());
    }

    let target = state
        .current_target()
        .ok_or_else(|| Error::RommUrlNotSet().to_string())?;
    let credential = PersistentCredential { token_id, token };
    credentials::save(&target, &credential)?;
    state.set_bearer_token(credential.token);
    Ok(())
}

#[tauri::command]
pub async fn command_clear_persistent_login(
    state: State<'_, ProxyAppState>,
) -> Result<PersistentLogoutState, String> {
    let Some(target) = state.current_target() else {
        return Ok(PersistentLogoutState {
            had_token: false,
            had_session: false,
        });
    };

    let credential = match credentials::load(&target) {
        Ok(credential) => credential,
        Err(error) => {
            state.clear_bearer_token();
            return Err(error);
        }
    };

    let had_token = credential.is_some();
    if let Some(credential) = credential.as_ref() {
        let path = format!("/api/client-tokens/{}", credential.token_id);
        let url = format!("{}{path}", target.trim_end_matches('/'));
        match state
            .client
            .request(Method::DELETE, url)
            .bearer_auth(&credential.token)
            .send()
            .await
        {
            Ok(response) if response.status().is_success() => {}
            Ok(_) | Err(_) => {}
        }
    }

    let had_session = state.has_session();
    state.clear_bearer_token();
    credentials::delete(&target)?;

    Ok(PersistentLogoutState {
        had_token,
        had_session,
    })
}
