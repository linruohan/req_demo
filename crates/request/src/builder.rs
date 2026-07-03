use crate::error::RequestError;
use crate::client::RequestClient;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue, COOKIE};
use serde::de::DeserializeOwned;
use serde::Serialize;
use std::collections::HashMap;
use std::str::FromStr;

pub struct RequestBuilder<'a> {
    client: &'a RequestClient,
    method: reqwest::Method,
    url: String,
    headers: HeaderMap,
    params: HashMap<String, String>,
}

impl<'a> RequestBuilder<'a> {
    pub fn new(client: &'a RequestClient, method: reqwest::Method, url: &str, headers: HeaderMap) -> Self {
        RequestBuilder {
            client,
            method,
            url: url.to_string(),
            headers,
            params: HashMap::new(),
        }
    }

    pub fn header(mut self, key: &str, value: &str) -> Self {
        if let (Ok(header_name), Ok(header_value)) = (HeaderName::from_str(key), HeaderValue::from_str(value)) {
            self.headers.insert(header_name, header_value);
        }
        self
    }

    pub fn headers(mut self, headers: &HashMap<&str, &str>) -> Self {
        for (key, value) in headers {
            if let (Ok(header_name), Ok(header_value)) = (HeaderName::from_str(*key), HeaderValue::from_str(value)) {
                self.headers.insert(header_name, header_value);
            }
        }
        self
    }

    pub fn param(mut self, key: &str, value: &str) -> Self {
        self.params.insert(key.to_string(), value.to_string());
        self
    }

    pub fn params(mut self, params: &HashMap<&str, &str>) -> Self {
        for (key, value) in params {
            self.params.insert(key.to_string(), value.to_string());
        }
        self
    }

    pub fn cookie(mut self, name: &str, value: &str) -> Self {
        if let Ok(cookie_value) = HeaderValue::from_str(&format!("{}={}", name, value)) {
            self.headers.append(COOKIE, cookie_value);
        }
        self
    }

    pub fn json<B: Serialize>(self, body: &'a B) -> RequestBuilderJson<'a, B> {
        RequestBuilderJson {
            client: self.client,
            method: self.method,
            url: self.url,
            headers: self.headers,
            params: self.params,
            body,
        }
    }

    pub fn form(self, body: HashMap<String, String>) -> RequestBuilderForm<'a> {
        RequestBuilderForm {
            client: self.client,
            method: self.method,
            url: self.url,
            headers: self.headers,
            params: self.params,
            body,
        }
    }

    pub async fn send<T: DeserializeOwned>(self) -> Result<T, RequestError> {
        let url = &self.url;
        let mut request = self.client.client.request(self.method, url);

        request = request.headers(self.headers);

        for (key, value) in self.params {
            request = request.query(&[(key.as_str(), value.as_str())]);
        }

        let response = request
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;

        self.client.handle_response(response, url).await
    }

    pub async fn send_text(self) -> Result<String, RequestError> {
        let url = &self.url;
        let mut request = self.client.client.request(self.method, url);

        request = request.headers(self.headers);

        for (key, value) in self.params {
            request = request.query(&[(key.as_str(), value.as_str())]);
        }

        let response = request
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;

        self.client.handle_text_response(response, url).await
    }
}

pub struct RequestBuilderJson<'a, B: Serialize> {
    client: &'a RequestClient,
    method: reqwest::Method,
    url: String,
    headers: HeaderMap,
    params: HashMap<String, String>,
    body: &'a B,
}

impl<'a, B: Serialize> RequestBuilderJson<'a, B> {
    pub fn header(mut self, key: &str, value: &str) -> Self {
        if let (Ok(header_name), Ok(header_value)) = (HeaderName::from_str(key), HeaderValue::from_str(value)) {
            self.headers.insert(header_name, header_value);
        }
        self
    }

    pub fn param(mut self, key: &str, value: &str) -> Self {
        self.params.insert(key.to_string(), value.to_string());
        self
    }

    pub async fn send<T: DeserializeOwned>(self) -> Result<T, RequestError> {
        let url = &self.url;
        let mut request = self.client.client.request(self.method, url);

        request = request.headers(self.headers);

        for (key, value) in self.params {
            request = request.query(&[(key.as_str(), value.as_str())]);
        }

        request = request.json(self.body);

        let response = request
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;

        self.client.handle_response(response, url).await
    }

    pub async fn send_text(self) -> Result<String, RequestError> {
        let url = &self.url;
        let mut request = self.client.client.request(self.method, url);

        request = request.headers(self.headers);

        for (key, value) in self.params {
            request = request.query(&[(key.as_str(), value.as_str())]);
        }

        request = request.json(self.body);

        let response = request
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;

        self.client.handle_text_response(response, url).await
    }
}

pub struct RequestBuilderForm<'a> {
    client: &'a RequestClient,
    method: reqwest::Method,
    url: String,
    headers: HeaderMap,
    params: HashMap<String, String>,
    body: HashMap<String, String>,
}

impl<'a> RequestBuilderForm<'a> {
    pub fn header(mut self, key: &str, value: &str) -> Self {
        if let (Ok(header_name), Ok(header_value)) = (HeaderName::from_str(key), HeaderValue::from_str(value)) {
            self.headers.insert(header_name, header_value);
        }
        self
    }

    pub fn param(mut self, key: &str, value: &str) -> Self {
        self.params.insert(key.to_string(), value.to_string());
        self
    }

    pub async fn send<T: DeserializeOwned>(self) -> Result<T, RequestError> {
        let url = &self.url;
        let mut request = self.client.client.request(self.method, url);

        request = request.headers(self.headers);

        for (key, value) in self.params {
            request = request.query(&[(key.as_str(), value.as_str())]);
        }

        request = request.form(&self.body);

        let response = request
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;

        self.client.handle_response(response, url).await
    }

    pub async fn send_text(self) -> Result<String, RequestError> {
        let url = &self.url;
        let mut request = self.client.client.request(self.method, url);

        request = request.headers(self.headers);

        for (key, value) in self.params {
            request = request.query(&[(key.as_str(), value.as_str())]);
        }

        request = request.form(&self.body);

        let response = request
            .send()
            .await
            .map_err(|e| RequestError::new(format!("Failed to send request")).with_url(url).with_cause(&e.to_string()))?;

        self.client.handle_text_response(response, url).await
    }
}