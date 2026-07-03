use crate::error::RequestError;
use reqwest::Client;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, COOKIE};
use reqwest::multipart;
use serde::de::DeserializeOwned;
use serde_json;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::str::FromStr;
use std::time::Duration;

const DEFAULT_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:154.0) Gecko/20100101 Firefox/154.0";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);

pub trait RequestClient {
    fn client(&self) -> &Client;
    fn headers(&self) -> &HeaderMap;

    async fn get<T: DeserializeOwned>(
        &self,
        url: &str,
        params: Option<&HashMap<&str, &str>>,
        json: Option<&serde_json::Value>,
        data: Option<&HashMap<String, String>>,
        file_path: Option<&str>,
    ) -> Result<T, RequestError> {
        let mut request = self.client().get(url).headers(self.headers().clone());

        if let Some(p) = params {
            for (key, value) in p {
                request = request.query(&[(*key, *value)]);
            }
        }

        if let Some(j) = json {
            request = request.json(j);
        }

        if let Some(d) = data {
            request = request.form(d);
        }

        if let Some(path) = file_path {
            let file_name = Path::new(path).file_name().unwrap_or_default().to_string_lossy().to_string();
            let file_content = fs::read(path).map_err(|e| {
                RequestError::new(format!("Failed to read file: {}", e))
                    .with_url(url)
            })?;
            let file_part = multipart::Part::bytes(file_content).file_name(file_name);
            let form = multipart::Form::new().part("file", file_part);
            request = request.multipart(form);
        }

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn get_text(
        &self,
        url: &str,
        params: Option<&HashMap<&str, &str>>,
        json: Option<&serde_json::Value>,
        data: Option<&HashMap<String, String>>,
        file_path: Option<&str>,
    ) -> Result<String, RequestError> {
        let mut request = self.client().get(url).headers(self.headers().clone());

        if let Some(p) = params {
            for (key, value) in p {
                request = request.query(&[(*key, *value)]);
            }
        }

        if let Some(j) = json {
            request = request.json(j);
        }

        if let Some(d) = data {
            request = request.form(d);
        }

        if let Some(path) = file_path {
            let file_name = Path::new(path).file_name().unwrap_or_default().to_string_lossy().to_string();
            let file_content = fs::read(path).map_err(|e| {
                RequestError::new(format!("Failed to read file: {}", e))
                    .with_url(url)
            })?;
            let file_part = multipart::Part::bytes(file_content).file_name(file_name);
            let form = multipart::Form::new().part("file", file_part);
            request = request.multipart(form);
        }

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn post<T: DeserializeOwned>(
        &self,
        url: &str,
        json: Option<&serde_json::Value>,
        data: Option<&HashMap<String, String>>,
        file_path: Option<&str>,
    ) -> Result<T, RequestError> {
        let mut request = self.client().post(url).headers(self.headers().clone());
        request = self.apply_request_body(request, json, data, file_path, url).await?;

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn post_text(
        &self,
        url: &str,
        json: Option<&serde_json::Value>,
        data: Option<&HashMap<String, String>>,
        file_path: Option<&str>,
    ) -> Result<String, RequestError> {
        let mut request = self.client().post(url).headers(self.headers().clone());
        request = self.apply_request_body(request, json, data, file_path, url).await?;

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn put<T: DeserializeOwned>(
        &self,
        url: &str,
        json: Option<&serde_json::Value>,
        data: Option<&HashMap<String, String>>,
        file_path: Option<&str>,
    ) -> Result<T, RequestError> {
        let mut request = self.client().put(url).headers(self.headers().clone());
        request = self.apply_request_body(request, json, data, file_path, url).await?;

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn put_text(
        &self,
        url: &str,
        json: Option<&serde_json::Value>,
        data: Option<&HashMap<String, String>>,
        file_path: Option<&str>,
    ) -> Result<String, RequestError> {
        let mut request = self.client().put(url).headers(self.headers().clone());
        request = self.apply_request_body(request, json, data, file_path, url).await?;

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn delete<T: DeserializeOwned>(
        &self,
        url: &str,
        json: Option<&serde_json::Value>,
        data: Option<&HashMap<String, String>>,
        file_path: Option<&str>,
    ) -> Result<T, RequestError> {
        let mut request = self.client().delete(url).headers(self.headers().clone());
        request = self.apply_request_body(request, json, data, file_path, url).await?;

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn delete_text(
        &self,
        url: &str,
        json: Option<&serde_json::Value>,
        data: Option<&HashMap<String, String>>,
        file_path: Option<&str>,
    ) -> Result<String, RequestError> {
        let mut request = self.client().delete(url).headers(self.headers().clone());
        request = self.apply_request_body(request, json, data, file_path, url).await?;

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn patch<T: DeserializeOwned>(
        &self,
        url: &str,
        json: Option<&serde_json::Value>,
        data: Option<&HashMap<String, String>>,
        file_path: Option<&str>,
    ) -> Result<T, RequestError> {
        let mut request = self.client().patch(url).headers(self.headers().clone());
        request = self.apply_request_body(request, json, data, file_path, url).await?;

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn patch_text(
        &self,
        url: &str,
        json: Option<&serde_json::Value>,
        data: Option<&HashMap<String, String>>,
        file_path: Option<&str>,
    ) -> Result<String, RequestError> {
        let mut request = self.client().patch(url).headers(self.headers().clone());
        request = self.apply_request_body(request, json, data, file_path, url).await?;

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn apply_request_body<'a>(
        &self,
        mut request: reqwest::RequestBuilder,
        json: Option<&'a serde_json::Value>,
        data: Option<&'a HashMap<String, String>>,
        file_path: Option<&'a str>,
        url: &str,
    ) -> Result<reqwest::RequestBuilder, RequestError> {
        if let Some(j) = json {
            request = request.json(j);
        } else if let Some(d) = data {
            request = request.form(d);
        } else if let Some(path) = file_path {
            let file_name = Path::new(path).file_name().unwrap_or_default().to_string_lossy().to_string();
            let file_content = fs::read(path).map_err(|e| {
                RequestError::new(format!("Failed to read file: {}", e))
                    .with_url(url)
            })?;
            let file_part = multipart::Part::bytes(file_content).file_name(file_name);
            let form = multipart::Form::new().part("file", file_part);
            request = request.multipart(form);
        }
        Ok(request)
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

        let body = response.text().await.map_err(|e| {
            RequestError::new(format!("Failed to read response body")).with_url(url).with_cause(&e.to_string())
        })?;

        serde_json::from_str(&body).map_err(|e| {
            RequestError::new(format!("Failed to parse JSON response"))
                .with_url(url)
                .with_cause(&e.to_string())
                .with_response_text(&body)
        })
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
    headers: HeaderMap,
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
            headers,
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
            self.headers.insert(header_name, header_value);
        }
        self
    }

    pub fn cookie(mut self, name: &str, value: &str) -> Self {
        let existing_cookie = self.headers.get(COOKIE).map(|v| v.to_str().unwrap_or(""));
        let new_cookie = match existing_cookie {
            Some("") | None => format!("{}={}", name, value),
            Some(cookie) => format!("{}; {}={}", cookie, name, value),
        };
        if let Ok(cookie_value) = HeaderValue::from_str(&new_cookie) {
            self.headers.insert(COOKIE, cookie_value);
        }
        self
    }

    pub fn headers_mut(&mut self) -> &mut HeaderMap {
        &mut self.headers
    }
}

impl RequestClient for HttpClient {
    fn client(&self) -> &Client {
        &self.client
    }

    fn headers(&self) -> &HeaderMap {
        &self.headers
    }
}