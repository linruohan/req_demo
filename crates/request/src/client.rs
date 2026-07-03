use crate::builder::RequestBuilder;
use crate::error::RequestError;
use reqwest::Client;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, COOKIE};
use serde::de::DeserializeOwned;
use std::collections::HashMap;
use std::str::FromStr;
use std::time::Duration;

pub struct RequestClient {
    pub(crate) client: Client,
    default_headers: HeaderMap,
    cookies: HashMap<String, String>,
}

const DEFAULT_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:154.0) Gecko/20100101 Firefox/154.0";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);

impl Default for RequestClient {
    fn default() -> Self {
        let mut headers = HeaderMap::new();
        if let (Ok(header_name), Ok(header_value)) = (HeaderName::from_str("User-Agent"), HeaderValue::from_str(DEFAULT_USER_AGENT)) {
            headers.insert(header_name, header_value);
        }
        RequestClient {
            client: Client::builder().timeout(DEFAULT_TIMEOUT).danger_accept_invalid_certs(true).build().unwrap(),
            default_headers: headers,
            cookies: HashMap::new(),
        }
    }
}

impl RequestClient {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn timeout(mut self, duration: Duration) -> Self {
        self.client = Client::builder().timeout(duration).danger_accept_invalid_certs(true).build().unwrap();
        self
    }

    pub fn header(mut self, key: &str, value: &str) -> Self {
        if let (Ok(header_name), Ok(header_value)) = (HeaderName::from_str(key), HeaderValue::from_str(value)) {
            self.default_headers.insert(header_name, header_value);
        }
        self
    }

    pub fn headers(mut self, headers: &HashMap<&str, &str>) -> Self {
        for (key, value) in headers {
            if let (Ok(header_name), Ok(header_value)) = (HeaderName::from_str(*key), HeaderValue::from_str(value)) {
                self.default_headers.insert(header_name, header_value);
            }
        }
        self
    }

    pub fn insert_header(&mut self, key: &str, value: &str) -> bool {
        if let (Ok(header_name), Ok(header_value)) = (HeaderName::from_str(key), HeaderValue::from_str(value)) {
            self.default_headers.insert(header_name, header_value);
            true
        } else {
            false
        }
    }

    pub fn remove_header(&mut self, key: &str) -> Option<HeaderValue> {
        HeaderName::from_str(key).ok().and_then(|name| self.default_headers.remove(&name))
    }

    pub fn update_header(&mut self, key: &str, value: &str) -> bool {
        self.insert_header(key, value)
    }

    pub fn get_header(&self, key: &str) -> Option<&HeaderValue> {
        HeaderName::from_str(key).ok().and_then(|name| self.default_headers.get(&name))
    }

    pub fn contains_header(&self, key: &str) -> bool {
        HeaderName::from_str(key).ok().map(|name| self.default_headers.contains_key(&name)).unwrap_or(false)
    }

    pub fn cookie(mut self, name: &str, value: &str) -> Self {
        self.cookies.insert(name.to_string(), value.to_string());
        self
    }

    pub fn cookies(mut self, cookies: &HashMap<&str, &str>) -> Self {
        for (key, value) in cookies {
            self.cookies.insert(key.to_string(), value.to_string());
        }
        self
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

    fn create_request_builder(&self, method: reqwest::Method, url: &str) -> RequestBuilder<'_> {
        RequestBuilder::new(self, method, url, self.build_headers())
    }

    pub fn get(&self, url: &str) -> RequestBuilder<'_> {
        self.create_request_builder(reqwest::Method::GET, url)
    }

    pub fn post(&self, url: &str) -> RequestBuilder<'_> {
        self.create_request_builder(reqwest::Method::POST, url)
    }

    pub fn put(&self, url: &str) -> RequestBuilder<'_> {
        self.create_request_builder(reqwest::Method::PUT, url)
    }

    pub fn delete(&self, url: &str) -> RequestBuilder<'_> {
        self.create_request_builder(reqwest::Method::DELETE, url)
    }

    pub fn patch(&self, url: &str) -> RequestBuilder<'_> {
        self.create_request_builder(reqwest::Method::PATCH, url)
    }

    pub(crate) async fn handle_response<T: DeserializeOwned>(
        &self,
        response: reqwest::Response,
        url: &str,
    ) -> Result<T, RequestError> {
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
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
            .await
            .map_err(|e| RequestError::new(format!("Failed to parse JSON response")).with_url(url).with_cause(&e.to_string()))
    }

    pub(crate) async fn handle_text_response(
        &self,
        response: reqwest::Response,
        url: &str,
    ) -> Result<String, RequestError> {
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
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
            .await
            .map_err(|e| RequestError::new(format!("Failed to parse response")).with_url(url).with_cause(&e.to_string()))
    }
}