use reqwest::{self, RequestBuilder};
use tauri::{AppHandle, Manager};

use crate::{enums::error::Error, proxy::ProxyAppState};

pub struct RommHttp {}

impl RommHttp {
    pub fn request(
        app_handle: &AppHandle,
        url: &str,
        method: reqwest::Method,
    ) -> Result<RequestBuilder, Error> {
        let proxy = app_handle
            .try_state::<ProxyAppState>()
            .ok_or(Error::RommUrlNotSet())?;
        proxy.request(url, method)?.ok_or(Error::RommUrlNotSet())
    }

    pub fn get(app_handle: &AppHandle, url: &str) -> Result<RequestBuilder, Error> {
        RommHttp::request(app_handle, url, reqwest::Method::GET)
    }
}
