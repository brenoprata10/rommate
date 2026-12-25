use tauri::AppHandle;
use tauri_plugin_shell::ShellExt;
use url::Url;

pub struct ExternalLinkService;

impl ExternalLinkService {
    pub fn is_internal_app_url(url: &Url) -> bool {
        matches!(
            (url.scheme(), url.host_str(), url.port()),
            ("tauri", Some("localhost"), _)
                | ("http" | "https", Some("tauri.localhost"), _)
                | ("http", Some("localhost"), Some(3000))
        )
    }

    pub fn is_supported_external_url(url: &Url) -> bool {
        matches!(url.scheme(), "http" | "https" | "mailto" | "tel")
            && !Self::is_internal_app_url(url)
    }

    #[allow(deprecated)]
    pub fn open_external_url(app: &AppHandle, url: &Url) -> Result<(), String> {
        if !Self::is_supported_external_url(url) {
            return Err("Unsupported external URL".to_string());
        }
        app.shell()
            .open(url.as_str(), None)
            .map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::ExternalLinkService;
    use url::Url;

    #[test]
    fn identifies_internal_app_urls() {
        for value in [
            "tauri://localhost/login",
            "http://tauri.localhost/login",
            "https://tauri.localhost/login",
            "http://localhost:3000/login",
        ] {
            let url = Url::parse(value).unwrap();
            assert!(ExternalLinkService::is_internal_app_url(&url), "{value}");
            assert!(
                !ExternalLinkService::is_supported_external_url(&url),
                "{value}"
            );
        }
    }

    #[test]
    fn supports_external_web_and_system_urls() {
        for value in [
            "https://example.com",
            "http://localhost:3001",
            "mailto:hello@example.com",
            "tel:+15551234567",
        ] {
            let url = Url::parse(value).unwrap();
            assert!(
                ExternalLinkService::is_supported_external_url(&url),
                "{value}"
            );
        }
    }

    #[test]
    fn rejects_unsupported_schemes() {
        let url = Url::parse("file:///etc/passwd").unwrap();
        assert!(!ExternalLinkService::is_supported_external_url(&url));
    }
}
