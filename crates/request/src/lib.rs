
use reqwest::blocking::Client;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use reqwest::StatusCode;
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

#[derive(Debug)]
pub struct RequestError {
    message: String,
    status_code: Option<StatusCode>,
}

impl RequestError {
    fn new(message: String) -> Self {
        RequestError {
            message,
            status_code: None,
        }
    }

    fn with_status_code(message: String, status_code: StatusCode) -> Self {
        RequestError {
            message,
            status_code: Some(status_code),
        }
    }
}

impl fmt::Display for RequestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.status_code {
            Some(code) => write!(f, "Request error [{}]: {}", code, self.message),
            None => write!(f, "Request error: {}", self.message),
        }
    }
}

impl std::error::Error for RequestError {}

pub struct RequestClient {
    client: Client,
    base_url: Option<String>,
    default_headers: HeaderMap,
}

impl Default for RequestClient {
    fn default() -> Self {
        RequestClient {
            client: Client::new(),
            base_url: None,
            default_headers: HeaderMap::new(),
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

    fn build_url(&self, path: &str) -> String {
        match &self.base_url {
            Some(base) => format!("{}{}", base, path),
            None => path.to_string(),
        }
    }

    pub fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T, RequestError> {
        let url = self.build_url(path);
        let response = self
            .client
            .get(&url)
            .headers(self.default_headers.clone())
            .send()
            .map_err(|e| RequestError::new(format!("Failed to send request: {}", e)))?;

        self.handle_response(response)
    }

    pub fn get_text(&self, path: &str) -> Result<String, RequestError> {
        let url = self.build_url(path);
        let response = self
            .client
            .get(&url)
            .headers(self.default_headers.clone())
            .send()
            .map_err(|e| RequestError::new(format!("Failed to send request: {}", e)))?;

        if !response.status().is_success() {
            return Err(RequestError::with_status_code(
                format!("Request failed with status {}", response.status()),
                response.status(),
            ));
        }

        response
            .text()
            .map_err(|e| RequestError::new(format!("Failed to parse response: {}", e)))
    }

    pub fn post<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, RequestError> {
        let url = self.build_url(path);
        let response = self
            .client
            .post(&url)
            .headers(self.default_headers.clone())
            .json(body)
            .send()
            .map_err(|e| RequestError::new(format!("Failed to send request: {}", e)))?;

        self.handle_response(response)
    }

    pub fn put<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T, RequestError> {
        let url = self.build_url(path);
        let response = self
            .client
            .put(&url)
            .headers(self.default_headers.clone())
            .json(body)
            .send()
            .map_err(|e| RequestError::new(format!("Failed to send request: {}", e)))?;

        self.handle_response(response)
    }

    pub fn delete<T: DeserializeOwned>(&self, path: &str) -> Result<T, RequestError> {
        let url = self.build_url(path);
        let response = self
            .client
            .delete(&url)
            .headers(self.default_headers.clone())
            .send()
            .map_err(|e| RequestError::new(format!("Failed to send request: {}", e)))?;

        self.handle_response(response)
    }

    fn handle_response<T: DeserializeOwned>(
        &self,
        response: reqwest::blocking::Response,
    ) -> Result<T, RequestError> {
        if !response.status().is_success() {
            return Err(RequestError::with_status_code(
                format!("Request failed with status {}", response.status()),
                response.status(),
            ));
        }

        response
            .json()
            .map_err(|e| RequestError::new(format!("Failed to parse JSON response: {}", e)))
    }
}