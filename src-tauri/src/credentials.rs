use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const SERVICE: &str = "com.brenoprata.rommate";

#[derive(Serialize, Deserialize)]
pub struct PersistentCredential {
    pub token_id: i64,
    pub token: String,
}

fn account_for_target(target: &str) -> String {
    let digest = Sha256::digest(target.trim_end_matches('/').as_bytes());
    let build = if cfg!(debug_assertions) {
        "development"
    } else {
        "release"
    };
    format!("{build}:{}", hex::encode(digest))
}

fn entry(target: &str) -> Result<keyring::Entry, keyring::Error> {
    keyring::Entry::new(SERVICE, &account_for_target(target))
}

pub fn load(target: &str) -> Result<Option<PersistentCredential>, String> {
    let entry = entry(target).map_err(|error| error.to_string())?;
    let stored = match entry.get_password() {
        Ok(stored) => stored,
        Err(keyring::Error::NoEntry) => return Ok(None),
        Err(error) => return Err(error.to_string()),
    };
    serde_json::from_str(&stored)
        .map(Some)
        .map_err(|error| error.to_string())
}

pub fn save(target: &str, credential: &PersistentCredential) -> Result<(), String> {
    let entry = entry(target).map_err(|error| error.to_string())?;
    let stored = serde_json::to_string(credential).map_err(|error| error.to_string())?;
    entry
        .set_password(&stored)
        .map_err(|error| error.to_string())
}

pub fn delete(target: &str) -> Result<(), String> {
    let entry = entry(target).map_err(|error| error.to_string())?;
    match entry.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::account_for_target;

    #[test]
    fn target_key_is_normalized_and_build_scoped() {
        assert_eq!(
            account_for_target("https://romm.example/"),
            account_for_target("https://romm.example")
        );
        assert!(account_for_target("https://romm.example").starts_with(
            if cfg!(debug_assertions) {
                "development:"
            } else {
                "release:"
            }
        ));
        assert_ne!(
            account_for_target("https://romm.example"),
            account_for_target("https://other.example")
        );
    }
}
