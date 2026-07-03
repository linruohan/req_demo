use crate::types::{CreatedTodo, NewTodo, Todo};
use request::{RequestClient, RequestError};
use reqwest::Client;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use std::collections::HashMap;
use std::str::FromStr;
use std::time::Duration;

pub struct DemoTask {
    client: Client,
    default_headers: HeaderMap,
    cookies: HashMap<String, String>,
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
            default_headers: headers,
            cookies: HashMap::new(),
            base_url: "https://jsonplaceholder.typicode.com".to_string(),
        }
    }

    pub async fn get_todo(&self, id: u32) -> Result<Todo, RequestError> {
        self.get(&format!("{}/todos/{}", self.base_url, id)).await
    }

    pub async fn get_todos(&self, limit: u32) -> Result<Vec<Todo>, RequestError> {
        let limit_str = limit.to_string();
        let mut params = HashMap::new();
        params.insert("_limit", &limit_str as &str);
        self.get_with_params(&format!("{}/todos", self.base_url), &params).await
    }

    pub async fn create_todo(&self, title: &str) -> Result<CreatedTodo, RequestError> {
        let new_todo = NewTodo {
            title: title.to_string(),
            completed: false,
            user_id: 1,
        };
        self.post(&format!("{}/todos", self.base_url), &new_todo).await
    }

    pub async fn update_todo(&self, id: u32, title: &str, completed: bool) -> Result<Todo, RequestError> {
        let update_data = serde_json::json!({
            "title": title,
            "completed": completed
        });
        self.put(&format!("{}/todos/{}", self.base_url, id), &update_data).await
    }

    pub async fn delete_todo(&self, id: u32) -> Result<String, RequestError> {
        self.delete_text(&format!("{}/todos/{}", self.base_url, id)).await
    }
}

impl RequestClient for DemoTask {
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