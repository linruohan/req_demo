use crate::types::{CreatedTodo, Todo};
use request::{RequestClient, RequestError};
use reqwest::Client;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use serde_json;
use std::str::FromStr;
use std::time::Duration;

pub struct DemoTask {
    client: Client,
    headers: HeaderMap,
    base_url: String,
}

impl DemoTask {
    pub fn new() -> Self {
        let mut headers = HeaderMap::new();
        if let (Ok(header_name), Ok(header_value)) = (
            HeaderName::from_str("User-Agent"),
            HeaderValue::from_str("Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:154.0) Gecko/20100101 Firefox/154.0"),
        ) {
            headers.insert(header_name, header_value);
        }
        DemoTask {
            client: Client::builder()
                .timeout(Duration::from_secs(5))
                .danger_accept_invalid_certs(true)
                .build()
                .unwrap(),
            headers,
            base_url: "https://jsonplaceholder.typicode.com".to_string(),
        }
    }

    pub async fn get_todo(&self, id: u32) -> Result<Todo, RequestError> {
        self.get(&format!("{}/todos/{}", self.base_url, id), None, None, None, None).await
    }

    pub async fn create_todo(&self, title: &str) -> Result<CreatedTodo, RequestError> {
        let new_todo = serde_json::json!({
            "title": title,
            "completed": false,
            "userId": 1,
        });
        self.post(&format!("{}/todos", self.base_url), Some(&new_todo), None, None).await
    }
}

impl RequestClient for DemoTask {
    fn client(&self) -> &Client {
        &self.client
    }

    fn headers(&self) -> &HeaderMap {
        &self.headers
    }
}