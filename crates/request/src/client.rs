use crate::error::RequestError;
use reqwest::Client;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, COOKIE};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::collections::HashMap;
use std::str::FromStr;
use std::time::Duration;

const DEFAULT_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:154.0) Gecko/20100101 Firefox/154.0";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);

pub trait RequestClient {
    fn client(&self) -> &Client;
    fn default_headers(&self) -> &HeaderMap;
    fn cookies(&self) -> &HashMap<String, String>;

    fn build_headers(&self) -> HeaderMap {
        let mut headers = self.default_headers().clone();
        if !self.cookies().is_empty() {
            let cookie_string: Vec<String> = self.cookies().iter().map(|(k, v)| format!("{}={}", k, v)).collect();
            if let Ok(cookie_value) = HeaderValue::from_str(&cookie_string.join("; ")) {
                headers.insert(COOKIE, cookie_value);
            }
        }
        headers
    }

    async fn get<T: DeserializeOwned>(&self, url: &str) -> Result<T, RequestError> {
        let response = self.client().get(url)
            .headers(self.build_headers())
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn get_with_params<T: DeserializeOwned>(&self, url: &str, params: &HashMap<&str, &str>) -> Result<T, RequestError> {
        let mut request = self.client().get(url).headers(self.build_headers());
        for (key, value) in params {
            request = request.query(&[(*key, *value)]);
        }
        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn get_text(&self, url: &str) -> Result<String, RequestError> {
        let response = self.client().get(url)
            .headers(self.build_headers())
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn get_text_with_params(&self, url: &str, params: &HashMap<&str, &str>) -> Result<String, RequestError> {
        let mut request = self.client().get(url).headers(self.build_headers());
        for (key, value) in params {
            request = request.query(&[(*key, *value)]);
        }
        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn post<T: DeserializeOwned>(&self, url: &str, json: &impl Serialize) -> Result<T, RequestError> {
        let response = self.client().post(url)
            .headers(self.build_headers())
            .json(json)
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn post_with_data<T: DeserializeOwned>(&self, url: &str, data: &HashMap<String, String>) -> Result<T, RequestError> {
        let response = self.client().post(url)
            .headers(self.build_headers())
            .form(data)
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn post_text(&self, url: &str, json: &impl Serialize) -> Result<String, RequestError> {
        let response = self.client().post(url)
            .headers(self.build_headers())
            .json(json)
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn post_text_with_data(&self, url: &str, data: &HashMap<String, String>) -> Result<String, RequestError> {
        let response = self.client().post(url)
            .headers(self.build_headers())
            .form(data)
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn put<T: DeserializeOwned>(&self, url: &str, json: &impl Serialize) -> Result<T, RequestError> {
        let response = self.client().put(url)
            .headers(self.build_headers())
            .json(json)
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn put_text(&self, url: &str, json: &impl Serialize) -> Result<String, RequestError> {
        let response = self.client().put(url)
            .headers(self.build_headers())
            .json(json)
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn delete<T: DeserializeOwned>(&self, url: &str) -> Result<T, RequestError> {
        let response = self.client().delete(url)
            .headers(self.build_headers())
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn delete_text(&self, url: &str) -> Result<String, RequestError> {
        let response = self.client().delete(url)
            .headers(self.build_headers())
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn patch<T: DeserializeOwned>(&self, url: &str, json: &impl Serialize) -> Result<T, RequestError> {
        let response = self.client().patch(url)
            .headers(self.build_headers())
            .json(json)
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn patch_text(&self, url: &str, json: &impl Serialize) -> Result<String, RequestError> {
        let response = self.client().patch(url)
            .headers(self.build_headers())
            .json(json)
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn handle_response<T: DeserializeOwned>(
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

    async fn handle_text_response(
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

pub struct HttpClient {
    client: Client,
    default_headers: HeaderMap,
    cookies: HashMap<String, String>,
}

impl Default for HttpClient {
    fn default() -> Self {
        let mut headers = HeaderMap::new();
        if let (Ok(header_name), Ok(header_value)) = (HeaderName::from_str("User-Agent"), HeaderValue::from_str(DEFAULT_USER_AGENT)) {
            headers.insert(header_name, header_value);
        }
        HttpClient {
            client: Client::builder()
                .timeout(DEFAULT_TIMEOUT)
                .danger_accept_invalid_certs(true)
                .build()
                .unwrap(),
            default_headers: headers,
            cookies: HashMap::new(),
        }
    }
}

impl HttpClient {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn timeout(mut self, duration: Duration) -> Self {
        self.client = Client::builder()
            .timeout(duration)
            .danger_accept_invalid_certs(true)
            .build()
            .unwrap();
        self
    }

    pub fn header(mut self, key: &str, value: &str) -> Self {
        if let (Ok(header_name), Ok(header_value)) = (HeaderName::from_str(key), HeaderValue::from_str(value)) {
            self.default_headers.insert(header_name, header_value);
        }
        self
    }

    pub fn cookie(mut self, name: &str, value: &str) -> Self {
        self.cookies.insert(name.to_string(), value.to_string());
        self
    }

    pub fn default_headers_mut(&mut self) -> &mut HeaderMap {
        &mut self.default_headers
    }

    pub fn cookies_mut(&mut self) -> &mut HashMap<String, String> {
        &mut self.cookies
    }
}

impl RequestClient for HttpClient {
    fn client(&self) -> &Client {
        &self.client
    }

    fn default_headers(&self) -> &HeaderMap {
        &self.default_headers
    }

    fn cookies(&self) -> &HashMap<String, String> {
        &self.cookies
    }
}