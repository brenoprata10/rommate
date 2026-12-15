use reqwest::{self, multipart::Form, RequestBuilder};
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

    pub fn request_multipart(
        app_handle: &AppHandle,
        url: &str,
        method: reqwest::Method,
        form: Form,
    ) -> Result<RequestBuilder, Error> {
        let boundary = form.boundary();
        let request = RommHttp::request(app_handle, url, method)?
            .header(
                "Content-Type",
                format!("multipart/form-data; boundary={}", boundary),
            )
            .multipart(form);

        Ok(request)
    }

    pub fn get(app_handle: &AppHandle, url: &str) -> Result<RequestBuilder, Error> {
        RommHttp::request(app_handle, url, reqwest::Method::GET)
    }

    pub fn post_multipart(
        app_handle: &AppHandle,
        url: &str,
        form: Form,
    ) -> Result<RequestBuilder, Error> {
        RommHttp::request_multipart(app_handle, url, reqwest::Method::POST, form)
    }
}
