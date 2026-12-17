use axum::{
    body::Bytes,
    extract::{Path, State},
    http::{header, HeaderMap, Method, StatusCode},
    response::{IntoResponse, Response},
};

use reqwest::{Method as RequestMethod, RequestBuilder};
use std::sync::{Arc, RwLock};
use url::Url;

use crate::{credentials, enums::error::Error};

#[derive(Clone, Default)]
struct ProxyAuth {
    session: Option<String>,
    csrf: Option<String>,
    bearer: Option<String>,
}

#[derive(Clone)]
pub struct ProxyAppState {
    pub target: Arc<RwLock<String>>,
    pub client: reqwest::Client,
    auth: Arc<RwLock<ProxyAuth>>,
}

impl ProxyAppState {
    pub fn new() -> Self {
        Self {
            target: Arc::new(RwLock::new(String::new())),
            // Keep shell-level proxy variables from redirecting LAN RomM traffic.
            client: reqwest::Client::builder()
                .no_proxy()
                .build()
                .expect("Could not initialize the RomM HTTP client"),
            auth: Arc::new(RwLock::new(ProxyAuth::default())),
        }
    }

    pub fn request(
        &self,
        path: &str,
        method: RequestMethod,
    ) -> Result<Option<RequestBuilder>, Error> {
        // A missing server target means there is nowhere to send this request.
        let target = self.target.read().unwrap().clone();
        if target.is_empty() {
            return Ok(None);
        }

        // Snapshot the auth state so credentials stay consistent while building the request.
        let auth = self.auth.read().unwrap().clone();
        let mut request = self
            .client
            .request(method, format!("{}{path}", target.trim_end_matches('/')));
        // Prefer a persistent client token; otherwise use the browser session and its CSRF token.
        if let Some(token) = auth.bearer {
            request = request.bearer_auth(token);
        } else {
            let session = auth.session.ok_or(Error::InvalidCredentials())?;
            let mut cookie = format!("romm_session={session}");
            if let Some(csrf) = &auth.csrf {
                cookie.push_str(&format!("; romm_csrftoken={csrf}"));
            }
            request = request.header(header::COOKIE, cookie);
            if let Some(csrf) = auth.csrf {
                request = request.header("x-csrftoken", csrf);
            }
        }

        Ok(Some(request))
    }

    pub fn current_target(&self) -> Option<String> {
        let target = self.target.read().unwrap().clone();
        (!target.is_empty()).then_some(target)
    }

    pub fn set_bearer_token(&self, token: String) {
        self.auth.write().unwrap().bearer = Some(token);
    }

    pub fn clear_bearer_token(&self) {
        self.auth.write().unwrap().bearer = None;
    }

    pub fn has_session(&self) -> bool {
        self.auth.read().unwrap().session.is_some()
    }

    fn capture_auth(&self, headers: &HeaderMap) {
        let Some(session) = cookie_value(headers, "romm_session") else {
            return;
        };
        let csrf = headers
            .get("x-csrftoken")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned)
            .or_else(|| cookie_value(headers, "romm_csrftoken"));

        let mut auth = self.auth.write().unwrap();
        auth.session = Some(session);
        if csrf.is_some() {
            auth.csrf = csrf;
        }
    }

    fn capture_response_auth(&self, headers: &HeaderMap) {
        let session = set_cookie_value(headers, "romm_session");
        let csrf = set_cookie_value(headers, "romm_csrftoken");
        let mut auth = self.auth.write().unwrap();
        if let Some(session) = session {
            auth.session = Some(session);
        }
        if let Some(csrf) = csrf {
            auth.csrf = Some(csrf);
        }
    }

    pub fn clear_auth(&self) {
        *self.auth.write().unwrap() = ProxyAuth::default();
    }
}

fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(header::COOKIE)?
        .to_str()
        .ok()?
        .split(';')
        .find_map(|cookie| {
            let (key, value) = cookie.trim().split_once('=')?;
            (key == name).then(|| value.to_owned())
        })
}

fn is_login_entrypoint(path: &str) -> bool {
    let path = path.trim_start_matches('/');
    path == "api/login" || path.starts_with("api/login/")
}

fn set_cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get_all(header::SET_COOKIE)
        .iter()
        .find_map(|cookie| {
            let (key, value) = cookie.to_str().ok()?.split(';').next()?.split_once('=')?;
            (key.trim() == name).then(|| value.trim().to_string())
        })
}

// Auth policy: use a bearer token first, skip stored auth on login routes, and otherwise
// preserve incoming session/CSRF headers while filling in any missing values from proxy state.
fn apply_proxy_auth(
    mut request: RequestBuilder,
    headers: &HeaderMap,
    bearer: Option<String>,
    login_entrypoint: bool,
    session: Option<String>,
    csrf: Option<String>,
) -> RequestBuilder {
    if let Some(token) = bearer {
        return request.bearer_auth(token);
    }
    if login_entrypoint {
        return request;
    }

    let session_cookie = session
        .filter(|_| cookie_value(headers, "romm_session").is_none())
        .map(|session| match csrf.as_deref() {
            Some(csrf) => format!("romm_session={session}; romm_csrftoken={csrf}"),
            None => format!("romm_session={session}"),
        });
    if let Some(cookie) = session_cookie {
        request = request.header(header::COOKIE, cookie);
    }

    let csrf_header_missing = headers
        .get("x-csrftoken")
        .and_then(|value| value.to_str().ok())
        .is_none_or(str::is_empty);
    if let Some(csrf) = csrf.filter(|_| csrf_header_missing) {
        request = request.header("x-csrftoken", csrf);
    }

    request
}

struct AuthResponseActions {
    clear_auth: bool,
    delete_saved_token: bool,
}

// Logout clears both auth stores regardless of the response status. A 401 clears
// session auth except on login routes; only a rejected bearer token clears the saved token.
fn auth_response_actions(
    status: StatusCode,
    logout_request: bool,
    used_bearer: bool,
    login_entrypoint: bool,
) -> AuthResponseActions {
    let unauthorized = status == StatusCode::UNAUTHORIZED;
    AuthResponseActions {
        clear_auth: logout_request || (unauthorized && (used_bearer || !login_entrypoint)),
        delete_saved_token: logout_request || (unauthorized && used_bearer),
    }
}

// Join the selected server, forwarded path, and raw query into the upstream URL.
fn build_upstream_url(base: &str, rest: &str, query: Option<&str>) -> String {
    let mut url = format!("{}/{}", base.trim_end_matches('/'), rest);
    if let Some(query) = query {
        url.push('?');
        url.push_str(query);
    }
    url
}

// Convert the selected server URL to the origin used when rewriting Origin and Referer.
fn build_upstream_origin(base: &str) -> Option<String> {
    let url = Url::parse(base).ok()?;
    let mut origin = format!("{}://{}", url.scheme(), url.host_str().unwrap_or_default());
    if let Some(port) = url.port() {
        origin.push(':');
        origin.push_str(&port.to_string());
    }
    Some(origin)
}

// Build the upstream request, forwarding safe headers and applying the proxy's auth policy.
fn build_upstream_request(
    mut request: RequestBuilder,
    headers: &HeaderMap,
    upstream_origin: Option<&str>,
    auth: ProxyAuth,
    login_entrypoint: bool,
) -> RequestBuilder {
    for (name, value) in headers.iter() {
        let key = name.as_str().to_ascii_lowercase();
        if auth.bearer.is_some()
            && ["authorization", "cookie", "x-csrftoken"].contains(&key.as_str())
        {
            continue;
        }
        if [
            "host",
            "connection",
            "keep-alive",
            "proxy-authenticate",
            "proxy-authorization",
            "te",
            "trailer",
            "trailers",
            "transfer-encoding",
            "upgrade",
            "content-length",
            "accept-encoding",
            "expect",
        ]
        .contains(&key.as_str())
        {
            continue;
        }
        if key == "origin" {
            if let Some(origin) = upstream_origin {
                request = request.header("origin", origin);
            }
            continue;
        }
        if key == "referer" {
            if let Some(origin) = upstream_origin {
                request = request.header("referer", format!("{}/", origin));
            }
            continue;
        }
        request = request.header(name, value);
    }

    apply_proxy_auth(
        request,
        headers,
        auth.bearer,
        login_entrypoint,
        auth.session,
        auth.csrf,
    )
}

// Capture upstream cookies and clear stale auth after logout or an applicable 401.
fn update_auth_from_response(
    state: &ProxyAppState,
    response: &reqwest::Response,
    method: &Method,
    rest: &str,
    base: &str,
    used_bearer: bool,
    login_entrypoint: bool,
) {
    state.capture_response_auth(response.headers());
    let logout_request =
        *method == Method::POST && rest.trim_start_matches('/').ends_with("logout");
    let actions = auth_response_actions(
        response.status(),
        logout_request,
        used_bearer,
        login_entrypoint,
    );
    if actions.clear_auth && state.current_target().as_deref() == Some(base) {
        state.clear_auth();
    }
    if actions.delete_saved_token && !base.is_empty() {
        let _ = credentials::delete(base);
    }
}

// Filter hop-by-hop response headers and buffer the body for Axum's response.
async fn build_proxy_response(response: reqwest::Response) -> Response {
    let status = response.status();
    let mut out_headers = HeaderMap::new();
    for (name, value) in response.headers().iter() {
        let key = name.as_str().to_ascii_lowercase();
        if [
            "content-length",
            "transfer-encoding",
            "content-encoding",
            "connection",
            "keep-alive",
            "proxy-authenticate",
            "proxy-authorization",
            "te",
            "trailer",
            "trailers",
            "upgrade",
        ]
        .contains(&key.as_str())
        {
            continue;
        }
        out_headers.append(name.clone(), value.clone());
    }

    // Keep forwarding every Set-Cookie header as before.
    for cookie in response.headers().get_all(header::SET_COOKIE).iter() {
        out_headers.append(header::SET_COOKIE, cookie.clone());
    }

    let bytes = match response.bytes().await {
        Ok(bytes) => bytes,
        Err(error) => {
            return (
                StatusCode::BAD_GATEWAY,
                format!("read body failed: {error}"),
            )
                .into_response();
        }
    };

    (status, out_headers, bytes).into_response()
}

#[derive(serde::Deserialize)]
pub struct SetTarget {
    target: String,
}

pub async fn set_target(
    State(state): State<ProxyAppState>,
    axum::Json(body): axum::Json<SetTarget>,
) -> impl IntoResponse {
    if !(body.target.starts_with("http://") || body.target.starts_with("https://")) {
        return (StatusCode::BAD_REQUEST, "invalid target");
    }
    let target = body.target.trim_end_matches('/').to_string();
    let mut current_target = state.target.write().unwrap();
    let changed = *current_target != target;
    if changed {
        *current_target = target.clone();
    }
    drop(current_target);
    if changed {
        state.clear_auth();
        if let Ok(Some(credential)) = credentials::load(&target) {
            state.set_bearer_token(credential.token);
        }
    }
    (StatusCode::OK, "ok")
}

pub async fn get_target(State(state): State<ProxyAppState>) -> impl IntoResponse {
    (StatusCode::OK, state.target.read().unwrap().clone())
}

pub async fn proxy(
    State(state): State<ProxyAppState>,
    method: Method,
    headers: HeaderMap,
    axum::extract::RawQuery(query): axum::extract::RawQuery,
    Path(rest): Path<String>,
    body: Bytes,
) -> impl IntoResponse {
    state.capture_auth(&headers);
    let login_entrypoint = is_login_entrypoint(&rest);
    let mut auth = state.auth.read().unwrap().clone();
    if login_entrypoint {
        auth.bearer = None;
    }
    let used_bearer = auth.bearer.is_some();
    let base = state.target.read().unwrap().clone();
    let url = build_upstream_url(&base, &rest, query.as_deref());
    let upstream_origin = build_upstream_origin(&base);
    let request = state.client.request(method.clone(), &url).body(body);
    let request = build_upstream_request(
        request,
        &headers,
        upstream_origin.as_deref(),
        auth,
        login_entrypoint,
    );

    let response = match request.send().await {
        Ok(response) => response,
        Err(error) => {
            return (StatusCode::BAD_GATEWAY, format!("upstream error: {error}")).into_response();
        }
    };

    update_auth_from_response(
        &state,
        &response,
        &method,
        &rest,
        &base,
        used_bearer,
        login_entrypoint,
    );
    build_proxy_response(response).await
}

#[cfg(test)]
mod tests {
    use super::{
        apply_proxy_auth, build_upstream_origin, build_upstream_request, build_upstream_url,
        ProxyAppState, ProxyAuth,
    };
    use axum::{
        body::Bytes,
        http::{header, HeaderMap, HeaderValue},
    };
    use reqwest::{Client, Method};

    fn build_auth_request(
        headers: &HeaderMap,
        bearer: Option<String>,
        login_entrypoint: bool,
        session: Option<String>,
        csrf: Option<String>,
    ) -> reqwest::Request {
        let mut request = Client::new().get("http://romm.local/api/test");
        for (name, value) in headers {
            request = request.header(name, value);
        }

        apply_proxy_auth(request, headers, bearer, login_entrypoint, session, csrf)
            .build()
            .unwrap()
    }

    #[test]
    fn native_requests_use_the_proxy_session() {
        let state = ProxyAppState::new();
        *state.target.write().unwrap() = "http://romm.local".to_string();
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("romm_session=session-value; romm_csrftoken=csrf-value"),
        );
        headers.insert("x-csrftoken", HeaderValue::from_static("csrf-value"));
        state.capture_auth(&headers);

        let request = state
            .request("/api/roms/7", Method::GET)
            .unwrap()
            .unwrap()
            .build()
            .unwrap();

        assert_eq!(
            request.headers().get(header::COOKIE).unwrap(),
            "romm_session=session-value; romm_csrftoken=csrf-value"
        );
        assert_eq!(request.headers().get("x-csrftoken").unwrap(), "csrf-value");
        assert_eq!(request.url().as_str(), "http://romm.local/api/roms/7");
    }

    #[test]
    fn native_requests_use_the_saved_bearer_token() {
        let state = ProxyAppState::new();
        *state.target.write().unwrap() = "http://romm.local".to_string();
        state.set_bearer_token("rmm_example-token".to_string());
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("romm_session=old-session"),
        );
        state.capture_auth(&headers);

        let request = state
            .request("/api/users/me", Method::GET)
            .unwrap()
            .unwrap()
            .build()
            .unwrap();

        assert_eq!(
            request.headers().get(header::AUTHORIZATION).unwrap(),
            "Bearer rmm_example-token"
        );
        assert!(request.headers().get(header::COOKIE).is_none());
    }

    #[test]
    fn browser_sessions_are_retained_from_proxy_set_cookie_headers() {
        let state = ProxyAppState::new();
        *state.target.write().unwrap() = "http://romm.local".to_string();
        let mut headers = HeaderMap::new();
        headers.append(
            header::SET_COOKIE,
            HeaderValue::from_static("romm_session=session-value; Path=/; HttpOnly"),
        );
        headers.append(
            header::SET_COOKIE,
            HeaderValue::from_static("romm_csrftoken=csrf-value; Path=/"),
        );

        state.capture_response_auth(&headers);
        let request = state
            .request("/api/users/me", Method::GET)
            .unwrap()
            .unwrap()
            .build()
            .unwrap();

        assert_eq!(
            request.headers().get(header::COOKIE).unwrap(),
            "romm_session=session-value; romm_csrftoken=csrf-value"
        );
        assert_eq!(request.headers().get("x-csrftoken").unwrap(), "csrf-value");
    }

    #[test]
    fn login_routes_do_not_use_or_invalidate_saved_client_tokens() {
        assert!(super::is_login_entrypoint("api/login"));
        assert!(super::is_login_entrypoint("api/login/openid"));
        assert!(!super::is_login_entrypoint("api/users/me"));
        assert!(!super::is_login_entrypoint("api/logout"));
    }

    #[test]
    fn upstream_url_keeps_path_and_raw_query_and_origin_keeps_port() {
        assert_eq!(
            build_upstream_url("http://romm.local/", "api/roms", Some("q=a%20b&page=2")),
            "http://romm.local/api/roms?q=a%20b&page=2"
        );
        assert_eq!(
            build_upstream_origin("https://romm.local:8080/base"),
            Some("https://romm.local:8080".to_string())
        );
        assert_eq!(build_upstream_origin("not a url"), None);
    }

    #[test]
    fn upstream_request_rewrites_origin_and_skips_hop_by_hop_headers() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::ORIGIN,
            HeaderValue::from_static("tauri://localhost"),
        );
        headers.insert(
            header::REFERER,
            HeaderValue::from_static("tauri://localhost/games"),
        );
        headers.insert(
            header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        headers.insert(header::CONNECTION, HeaderValue::from_static("keep-alive"));

        let request = build_upstream_request(
            Client::new()
                .request(Method::POST, "http://romm.local/api/test")
                .body(Bytes::new()),
            &headers,
            Some("http://romm.local"),
            ProxyAuth::default(),
            false,
        )
        .build()
        .unwrap();

        assert_eq!(
            request.headers().get(header::ORIGIN).unwrap(),
            "http://romm.local"
        );
        assert_eq!(
            request.headers().get(header::REFERER).unwrap(),
            "http://romm.local/"
        );
        assert_eq!(
            request.headers().get(header::CONTENT_TYPE).unwrap(),
            "application/json"
        );
        assert!(request.headers().get(header::CONNECTION).is_none());
    }

    #[test]
    fn upstream_request_replaces_browser_credentials_with_bearer_token() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::AUTHORIZATION,
            HeaderValue::from_static("Basic incoming"),
        );
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("romm_session=incoming"),
        );
        headers.insert("x-csrftoken", HeaderValue::from_static("incoming-csrf"));
        let auth = ProxyAuth {
            bearer: Some("rmm_saved-token".to_string()),
            session: Some("stored-session".to_string()),
            csrf: Some("stored-csrf".to_string()),
        };

        let request = build_upstream_request(
            Client::new()
                .request(Method::GET, "http://romm.local/api/test")
                .body(Bytes::new()),
            &headers,
            None,
            auth,
            false,
        )
        .build()
        .unwrap();

        assert_eq!(
            request.headers().get(header::AUTHORIZATION).unwrap(),
            "Bearer rmm_saved-token"
        );
        assert!(request.headers().get(header::COOKIE).is_none());
        assert!(request.headers().get("x-csrftoken").is_none());
    }

    #[test]
    fn response_auth_actions_preserve_logout_and_unauthorized_behavior() {
        use super::{auth_response_actions, AuthResponseActions};
        use axum::http::StatusCode;

        let cases = [
            (
                "successful request",
                StatusCode::OK,
                false,
                false,
                false,
                AuthResponseActions {
                    clear_auth: false,
                    delete_saved_token: false,
                },
            ),
            (
                "login unauthorized",
                StatusCode::UNAUTHORIZED,
                false,
                false,
                true,
                AuthResponseActions {
                    clear_auth: false,
                    delete_saved_token: false,
                },
            ),
            (
                "session unauthorized",
                StatusCode::UNAUTHORIZED,
                false,
                false,
                false,
                AuthResponseActions {
                    clear_auth: true,
                    delete_saved_token: false,
                },
            ),
            (
                "bearer unauthorized",
                StatusCode::UNAUTHORIZED,
                false,
                true,
                false,
                AuthResponseActions {
                    clear_auth: true,
                    delete_saved_token: true,
                },
            ),
            (
                "successful logout",
                StatusCode::OK,
                true,
                false,
                false,
                AuthResponseActions {
                    clear_auth: true,
                    delete_saved_token: true,
                },
            ),
        ];

        for (name, status, logout, used_bearer, login_entrypoint, expected) in cases {
            let actual = auth_response_actions(status, logout, used_bearer, login_entrypoint);
            assert_eq!(
                (actual.clear_auth, actual.delete_saved_token),
                (expected.clear_auth, expected.delete_saved_token),
                "unexpected auth actions for {name}"
            );
        }
    }

    #[test]
    fn proxy_auth_prefers_bearer_token_over_stored_session() {
        let request = build_auth_request(
            &HeaderMap::new(),
            Some("rmm_saved-token".to_string()),
            false,
            Some("stored-session".to_string()),
            Some("stored-csrf".to_string()),
        );

        assert_eq!(
            request.headers().get(header::AUTHORIZATION).unwrap(),
            "Bearer rmm_saved-token"
        );
        assert!(request.headers().get(header::COOKIE).is_none());
        assert!(request.headers().get("x-csrftoken").is_none());
    }

    #[test]
    fn login_requests_do_not_receive_stored_session_or_csrf() {
        let request = build_auth_request(
            &HeaderMap::new(),
            None,
            true,
            Some("stored-session".to_string()),
            Some("stored-csrf".to_string()),
        );

        assert!(request.headers().get(header::COOKIE).is_none());
        assert!(request.headers().get("x-csrftoken").is_none());
    }

    #[test]
    fn proxy_auth_fills_missing_session_and_csrf_headers() {
        let request = build_auth_request(
            &HeaderMap::new(),
            None,
            false,
            Some("stored-session".to_string()),
            Some("stored-csrf".to_string()),
        );

        assert_eq!(
            request.headers().get(header::COOKIE).unwrap(),
            "romm_session=stored-session; romm_csrftoken=stored-csrf"
        );
        assert_eq!(request.headers().get("x-csrftoken").unwrap(), "stored-csrf");
    }

    #[test]
    fn proxy_auth_preserves_existing_session_and_csrf_headers() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("romm_session=incoming-session"),
        );
        headers.insert("x-csrftoken", HeaderValue::from_static("incoming-csrf"));

        let request = build_auth_request(
            &headers,
            None,
            false,
            Some("stored-session".to_string()),
            Some("stored-csrf".to_string()),
        );

        assert_eq!(
            request.headers().get(header::COOKIE).unwrap(),
            "romm_session=incoming-session"
        );
        assert_eq!(
            request.headers().get("x-csrftoken").unwrap(),
            "incoming-csrf"
        );
    }
}
