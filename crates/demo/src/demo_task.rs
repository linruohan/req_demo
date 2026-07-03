use crate::types::{CreatedTodo, Todo};
use request::{json, RequestClient, RequestError};
use reqwest::Client;
use reqwest::header::HeaderMap;

pub struct DemoTask {
    client: Client,
    headers: HeaderMap,
    base_url: String,
}

impl DemoTask {
    pub fn new() -> Self {
        DemoTask {
            client: Self::build_client(),
            headers: Self::build_default_headers(),
            base_url: "https://jsonplaceholder.typicode.com".to_string(),
        }
    }

    pub async fn get_todo(&self, id: u32) -> Result<Todo, RequestError> {
        self.get(&format!("{}/todos/{}", self.base_url, id), json!(null), json!(null), json!(null), json!(null)).await
    }

    pub async fn create_todo(&self, title: &str) -> Result<CreatedTodo, RequestError> {
        let new_todo = serde_json::json!({
            "title": title,
            "completed": false,
            "userId": 1,
        });
        self.post(&format!("{}/todos", self.base_url), new_todo, json!(null), json!(null)).await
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