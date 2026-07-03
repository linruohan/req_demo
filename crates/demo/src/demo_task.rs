use crate::types::{CreatedTodo, NewTodo, Todo};
use request::{RequestClient, RequestError};
use std::collections::HashMap;

pub struct DemoTask {
    client: RequestClient,
    base_url: String,
}

impl DemoTask {
    pub fn new() -> Self {
        DemoTask {
            client: RequestClient::new()
                .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:154.0) Gecko/20100101 Firefox/154.0"),
            base_url: "https://jsonplaceholder.typicode.com".to_string(),
        }
    }

    pub async fn get_todo(&self, id: u32) -> Result<Todo, RequestError> {
        self.client.get(&format!("{}/todos/{}", self.base_url, id)).await
    }

    pub async fn get_todos(&self, limit: u32) -> Result<Vec<Todo>, RequestError> {
        let limit_str = limit.to_string();
        let mut params = HashMap::new();
        params.insert("_limit", &limit_str as &str);
        self.client.get_with_params(&format!("{}/todos", self.base_url), &params).await
    }

    pub async fn create_todo(&self, title: &str) -> Result<CreatedTodo, RequestError> {
        let new_todo = NewTodo {
            title: title.to_string(),
            completed: false,
            user_id: 1,
        };
        self.client.post(&format!("{}/todos", self.base_url), &new_todo).await
    }

    pub async fn update_todo(&self, id: u32, title: &str, completed: bool) -> Result<Todo, RequestError> {
        let update_data = serde_json::json!({
            "title": title,
            "completed": completed
        });
        self.client.put(&format!("{}/todos/{}", self.base_url, id), &update_data).await
    }

    pub async fn delete_todo(&self, id: u32) -> Result<String, RequestError> {
        self.client.delete_text(&format!("{}/todos/{}", self.base_url, id)).await
    }
}