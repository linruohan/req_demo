use crate::types::{CreatedTodo, Todo};
use request::{Client, RequestError, json, new_client};
use reqwest::Client as ReqwestClient;
use reqwest::header::HeaderMap;

pub struct DemoTask {
    client: ReqwestClient,
    base_url: String,
}

impl DemoTask {
    pub fn new() -> Self {
        DemoTask {
            client: new_client(),
            base_url: "https://jsonplaceholder.typicode.com".to_string(),
        }
    }

    pub async fn get_todo(&self, id: u32) -> Result<Todo, RequestError> {
        self.get(
            &format!("{}/todos/{}", self.base_url, id),
            json!(null),
            json!(null),
            json!(null),
            json!(null),
        )
        .await
    }

    pub async fn create_todo(&self, title: &str) -> Result<CreatedTodo, RequestError> {
        let new_todo = json!({
            "title": title,
            "completed": false,
            "userId": 1,
        });
        self.post(
            &format!("{}/todos", self.base_url),
            new_todo,
            json!(null),
            json!(null),
        )
        .await
    }
}

impl Client for DemoTask {
    fn client(&self) -> &ReqwestClient {
        &self.client
    }

    fn headers(&self) -> &HeaderMap {
        static EMPTY: std::sync::OnceLock<HeaderMap> = std::sync::OnceLock::new();
        EMPTY.get_or_init(HeaderMap::new)
    }

    fn cookies(&self) -> &str {
        ""
    }
}
