use crate::error::RequestError;
use reqwest::Client;
use reqwest::header::HeaderMap;
use reqwest::multipart;
use serde::de::DeserializeOwned;
use serde_json;
use std::fs;
use std::path::Path;
use std::time::Duration;

const DEFAULT_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:154.0) Gecko/20100101 Firefox/154.0";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);

pub trait RequestClient {
    fn client(&self) -> &Client;
    fn headers(&self) -> &HeaderMap;

    fn build_client() -> Client {
        Client::builder()
            .cookie_store(true)
            .timeout(DEFAULT_TIMEOUT)
            .danger_accept_invalid_certs(true)
            .user_agent(DEFAULT_USER_AGENT)
            .build()
            .unwrap()
    }

    fn build_default_headers() -> HeaderMap {
        HeaderMap::new()
    }

    async fn get<T: DeserializeOwned>(
        &self,
        url: &str,
        params: serde_json::Value,
        json: serde_json::Value,
        data: serde_json::Value,
        file_path: serde_json::Value,
    ) -> Result<T, RequestError> {
        let mut request = self.client().get(url).headers(self.headers().clone());

        if let serde_json::Value::Object(obj) = params {
            for (key, value) in obj {
                if let serde_json::Value::String(val) = value {
                    request = request.query(&[(key, val)]);
                }
            }
        }

        if !json.is_null() {
            request = request.json(&json);
        }

        if let serde_json::Value::Object(obj) = data {
            let mut form_data = std::collections::HashMap::new();
            for (key, value) in obj {
                let val_str = match value {
                    serde_json::Value::String(s) => s,
                    _ => value.to_string(),
                };
                form_data.insert(key, val_str.to_string());
            }
            request = request.form(&form_data);
        }

        if let serde_json::Value::String(path) = file_path {
            let file_name = Path::new(&path).file_name().unwrap_or_default().to_string_lossy().to_string();
            let file_content = fs::read(&path).map_err(|e| {
                RequestError::new(format!("Failed to read file: {}", e))
                    .url(url)
            })?;
            let file_part = multipart::Part::bytes(file_content).file_name(file_name);
            let form = multipart::Form::new().part("file", file_part);
            request = request.multipart(form);
        }

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).url(url).cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn get_text(
        &self,
        url: &str,
        params: serde_json::Value,
        json: serde_json::Value,
        data: serde_json::Value,
        file_path: serde_json::Value,
    ) -> Result<String, RequestError> {
        let mut request = self.client().get(url).headers(self.headers().clone());

        if let serde_json::Value::Object(obj) = params {
            for (key, value) in obj {
                if let serde_json::Value::String(val) = value {
                    request = request.query(&[(key, val)]);
                }
            }
        }

        if !json.is_null() {
            request = request.json(&json);
        }

        if let serde_json::Value::Object(obj) = data {
            let mut form_data = std::collections::HashMap::new();
            for (key, value) in obj {
                let val_str = match value {
                    serde_json::Value::String(s) => s,
                    _ => value.to_string(),
                };
                form_data.insert(key, val_str.to_string());
            }
            request = request.form(&form_data);
        }

        if let serde_json::Value::String(path) = file_path {
            let file_name = Path::new(&path).file_name().unwrap_or_default().to_string_lossy().to_string();
            let file_content = fs::read(&path).map_err(|e| {
                RequestError::new(format!("Failed to read file: {}", e))
                    .url(url)
            })?;
            let file_part = multipart::Part::bytes(file_content).file_name(file_name);
            let form = multipart::Form::new().part("file", file_part);
            request = request.multipart(form);
        }

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).url(url).cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn post<T: DeserializeOwned>(
        &self,
        url: &str,
        json: serde_json::Value,
        data: serde_json::Value,
        file_path: serde_json::Value,
    ) -> Result<T, RequestError> {
        let mut request = self.client().post(url).headers(self.headers().clone());
        request = self.apply_request_body(request, json, data, file_path, url).await?;

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).url(url).cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn post_text(
        &self,
        url: &str,
        json: serde_json::Value,
        data: serde_json::Value,
        file_path: serde_json::Value,
    ) -> Result<String, RequestError> {
        let mut request = self.client().post(url).headers(self.headers().clone());
        request = self.apply_request_body(request, json, data, file_path, url).await?;

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).url(url).cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn put<T: DeserializeOwned>(
        &self,
        url: &str,
        json: serde_json::Value,
        data: serde_json::Value,
        file_path: serde_json::Value,
    ) -> Result<T, RequestError> {
        let mut request = self.client().put(url).headers(self.headers().clone());
        request = self.apply_request_body(request, json, data, file_path, url).await?;

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).url(url).cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn put_text(
        &self,
        url: &str,
        json: serde_json::Value,
        data: serde_json::Value,
        file_path: serde_json::Value,
    ) -> Result<String, RequestError> {
        let mut request = self.client().put(url).headers(self.headers().clone());
        request = self.apply_request_body(request, json, data, file_path, url).await?;

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).url(url).cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn delete<T: DeserializeOwned>(
        &self,
        url: &str,
        json: serde_json::Value,
        data: serde_json::Value,
        file_path: serde_json::Value,
    ) -> Result<T, RequestError> {
        let mut request = self.client().delete(url).headers(self.headers().clone());
        request = self.apply_request_body(request, json, data, file_path, url).await?;

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).url(url).cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn delete_text(
        &self,
        url: &str,
        json: serde_json::Value,
        data: serde_json::Value,
        file_path: serde_json::Value,
    ) -> Result<String, RequestError> {
        let mut request = self.client().delete(url).headers(self.headers().clone());
        request = self.apply_request_body(request, json, data, file_path, url).await?;

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).url(url).cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn patch<T: DeserializeOwned>(
        &self,
        url: &str,
        json: serde_json::Value,
        data: serde_json::Value,
        file_path: serde_json::Value,
    ) -> Result<T, RequestError> {
        let mut request = self.client().patch(url).headers(self.headers().clone());
        request = self.apply_request_body(request, json, data, file_path, url).await?;

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).url(url).cause(&e.to_string()))?;
        Self::handle_response(response, url).await
    }

    async fn patch_text(
        &self,
        url: &str,
        json: serde_json::Value,
        data: serde_json::Value,
        file_path: serde_json::Value,
    ) -> Result<String, RequestError> {
        let mut request = self.client().patch(url).headers(self.headers().clone());
        request = self.apply_request_body(request, json, data, file_path, url).await?;

        let response = request.send().await
            .map_err(|e| RequestError::new(format!("Failed to send request")).url(url).cause(&e.to_string()))?;
        Self::handle_text_response(response, url).await
    }

    async fn apply_request_body(
        &self,
        mut request: reqwest::RequestBuilder,
        json: serde_json::Value,
        data: serde_json::Value,
        file_path: serde_json::Value,
        url: &str,
    ) -> Result<reqwest::RequestBuilder, RequestError> {
        if !json.is_null() {
            request = request.json(&json);
        } else if let serde_json::Value::Object(obj) = data {
            let mut form_data = std::collections::HashMap::new();
            for (key, value) in obj {
                let val_str = match value {
                    serde_json::Value::String(s) => s,
                    _ => value.to_string(),
                };
                form_data.insert(key, val_str.to_string());
            }
            request = request.form(&form_data);
        } else if let serde_json::Value::String(path) = file_path {
            let file_name = Path::new(&path).file_name().unwrap_or_default().to_string_lossy().to_string();
            let file_content = fs::read(&path).map_err(|e| {
                RequestError::new(format!("Failed to read file: {}", e))
                    .url(url)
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
                RequestError::new(format!("Request failed with status {}", status))
                    .status_code(status)
                    .url(url)
                    .cause(&body),
            );
        }

        let body = response.text().await.map_err(|e| {
            RequestError::new(format!("Failed to read response body")).url(url).cause(&e.to_string())
        })?;

        serde_json::from_str(&body).map_err(|e| {
            RequestError::new(format!("Failed to parse JSON response"))
                .url(url)
                .cause(&e.to_string())
                .response_text(&body)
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
                RequestError::new(format!("Request failed with status {}", status))
                    .status_code(status)
                    .url(url)
                    .cause(&body),
            );
        }

        response
            .text()
            .await
            .map_err(|e| RequestError::new(format!("Failed to parse response")).url(url).cause(&e.to_string()))
    }
}