use crate::builder::RequestBuilder;
use crate::error::RequestError;
use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, COOKIE};
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::str::FromStr;

pub struct RequestClient {
    pub(crate) client: Client,
    base_url: Option<String>,
    default_headers: HeaderMap,
    cookies: HashMap<String, String>,
}

const DEFAULT_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:154.0) Gecko/20100101 Firefox/154.0";

impl Default for RequestClient {
    fn default() -> Self {
        let mut headers = HeaderMap::new();
        if let (Ok(header_name), Ok(header_value)) = (HeaderName::from_str("User-Agent"), HeaderValue::from_str(DEFAULT_USER_AGENT)) {
            headers.insert(header_name, header_value);
        }
        RequestClient {
            client: Client::new(),
            base_url: None,
            default_headers: headers,
            cookies: HashMap::new(),
        }
    }
}

impl RequestClient {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_base_url(mut self, base_url: &str) -> Self {
        self.base_url = Some(base_url.to_string());
        self
    }

    pub fn with_header(mut self, key: &str, value: &str) -> Self {
        if let (Ok(header_name), Ok(header_value)) = (HeaderName::from_str(key), HeaderValue::from_str(value)) {
            self.default_headers.insert(header_name, header_value);
        }
        self
    }

    pub fn with_headers(mut self, headers: &HashMap<&str, &str>) -> Self {
        for (key, value) in headers {
            if let (Ok(header_name), Ok(header_value)) = (HeaderName::from_str(*key), HeaderValue::from_str(value)) {
                self.default_headers.insert(header_name, header_value);
            }
        }
        self
    }

    pub fn with_cookie(mut self, name: &str, value: &str) -> Self {
        self.cookies.insert(name.to_string(), value.to_string());
        self
    }

    pub fn with_cookies(mut self, cookies: &HashMap<&str, &str>) -> Self {
        for (key, value) in cookies {
            self.cookies.insert(key.to_string(), value.to_string());
        }
        self
    }

    pub(crate) fn build_url(&self, path: &str) -> String {
        match &self.base_url {
            Some(base) => format!("{}{}", base, path),
            None => path.to_string(),
        }
    }

    fn build_headers(&self) -> HeaderMap {
        let mut headers = self.default_headers.clone();
        if !self.cookies.is_empty() {
            let cookie_string: Vec<String> = self.cookies.iter().map(|(k, v)| format!("{}={}", k, v)).collect();
            if let Ok(cookie_value) = HeaderValue::from_str(&cookie_string.join("; ")) {
                headers.insert(COOKIE, cookie_value);
            }
        }
        headers
    }

    fn create_request_builder(&self, method: reqwest::Method, path: &str) -> RequestBuilder<'_> {
        RequestBuilder::new(self, method, path, self.build_headers())
    }

    pub fn get(&self, path: &str) -> RequestBuilder<'_> {
        self.create_request_builder(reqwest::Method::GET, path)
    }

    pub fn post(&self, path: &str) -> RequestBuilder<'_> {
        self.create_request_builder(reqwest::Method::POST, path)
    }

    pub fn put(&self, path: &str) -> RequestBuilder<'_> {
        self.create_request_builder(reqwest::Method::PUT, path)
    }

    pub fn delete(&self, path: &str) -> RequestBuilder<'_> {
        self.create_request_builder(reqwest::Method::DELETE, path)
    }

    pub fn patch(&self, path: &str) -> RequestBuilder<'_> {
        self.create_request_builder(reqwest::Method::PATCH, path)
    }

    pub(crate) fn handle_response<T: DeserializeOwned>(
        &self,
        response: reqwest::blocking::Response,
        url: &str,
    ) -> Result<T, RequestError> {
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().unwrap_or_default();
            return Err(
                RequestError::with_status_code(
                    format!("Request failed with status {}", status),
                    status,
                )
                .with_url(url)
                .with_cause(&body),
            );
        }

        response
            .json()
            .map_err(|e| RequestError::new(format!("Failed to parse JSON response")).with_url(url).with_cause(&e.to_string()))
    }

    pub(crate) fn handle_text_response(
        &self,
        response: reqwest::blocking::Response,
        url: &str,
    ) -> Result<String, RequestError> {
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().unwrap_or_default();
            return Err(
                RequestError::with_status_code(
                    format!("Request failed with status {}", status),
                    status,
                )
                .with_url(url)
                .with_cause(&body),
            );
        }

        response
            .text()
            .map_err(|e| RequestError::new(format!("Failed to parse response")).with_url(url).with_cause(&e.to_string()))
    }
}