use axum::{
    body::Bytes,
    extract::{Path, State},
    http::{header, HeaderMap, Method, StatusCode},
    response::IntoResponse,
};

use reqwest::{Method as RequestMethod, RequestBuilder};
use std::sync::{Arc, RwLock};
use url::Url;

use crate::enums::error::Error;

#[derive(Clone, Default)]
struct ProxyAuth {
    session: Option<String>,
    csrf: Option<String>,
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
            client: reqwest::Client::new(),
            auth: Arc::new(RwLock::new(ProxyAuth::default())),
        }
    }

    pub fn request(
        &self,
        path: &str,
        method: RequestMethod,
    ) -> Result<Option<RequestBuilder>, Error> {
        let target = self.target.read().unwrap().clone();
        if target.is_empty() {
            return Ok(None);
        }

        let auth = self.auth.read().unwrap().clone();
        let session = auth.session.ok_or(Error::InvalidCredentials())?;
        let mut cookie = format!("romm_session={session}");
        if let Some(csrf) = &auth.csrf {
            cookie.push_str(&format!("; romm_csrftoken={csrf}"));
        }

        let mut request = self
            .client
            .request(method, format!("{}{path}", target.trim_end_matches('/')))
            .header(header::COOKIE, cookie);
        if let Some(csrf) = auth.csrf {
            request = request.header("x-csrftoken", csrf);
        }

        Ok(Some(request))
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

        *self.auth.write().unwrap() = ProxyAuth {
            session: Some(session),
            csrf,
        };
    }

    fn clear_auth(&self) {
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
        *current_target = target;
    }
    drop(current_target);
    if changed {
        state.clear_auth();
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
    let base = state.target.read().unwrap().clone();
    let mut url = format!("{}/{}", base.trim_end_matches('/'), rest);
    if let Some(q) = query {
        url.push('?');
        url.push_str(&q);
    }

    // Rewrite Origin/Referer to upstream (avoids CSRF 403s on many backends)
    let base_u = Url::parse(&base).ok();
    let upstream_origin = base_u.as_ref().map(|u| {
        let mut o = format!("{}://{}", u.scheme(), u.host_str().unwrap_or_default());
        if let Some(p) = u.port() {
            o.push(':');
            o.push_str(&p.to_string());
        }
        o
    });

    // Build upstream request
    let mut req = state.client.request(method.clone(), &url).body(body);

    // Copy request headers, skipping hop-by-hop and payload-sensitive ones
    for (name, value) in headers.iter() {
        let key = name.as_str().to_ascii_lowercase();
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
            if let Some(o) = &upstream_origin {
                req = req.header("origin", o);
            }
            continue;
        }
        if key == "referer" {
            if let Some(o) = &upstream_origin {
                req = req.header("referer", format!("{}/", o));
            }
            continue;
        }
        req = req.header(name, value);
    }

    let resp = match req.send().await {
        Ok(r) => r,
        Err(e) => return (StatusCode::BAD_GATEWAY, format!("upstream error: {e}")).into_response(),
    };

    let status = resp.status();
    if status == StatusCode::UNAUTHORIZED
        || (method == Method::POST && rest.trim_start_matches('/').ends_with("logout"))
    {
        state.clear_auth();
    }

    // Build safe response headers (don’t forward length/encoding/hop-by-hop)
    let mut out_headers = HeaderMap::new();
    for (k, v) in resp.headers().iter() {
        let key = k.as_str().to_ascii_lowercase();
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
        out_headers.append(k.clone(), v.clone());
    }

    // Optional: if upstream sets Domain in Set-Cookie and you want cookies on localhost,
    // strip Domain=... below. Otherwise, just forward as-is:
    for val in resp.headers().get_all(header::SET_COOKIE).iter() {
        out_headers.append(header::SET_COOKIE, val.clone());
    }

    // Aggregate body; let hyper set the right Content-Length
    let bytes = match resp.bytes().await {
        Ok(b) => b,
        Err(e) => {
            return (StatusCode::BAD_GATEWAY, format!("read body failed: {e}")).into_response()
        }
    };

    (status, out_headers, bytes).into_response()
}

#[cfg(test)]
mod tests {
    use super::ProxyAppState;
    use axum::http::{header, HeaderMap, HeaderValue};
    use reqwest::Method;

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
}
