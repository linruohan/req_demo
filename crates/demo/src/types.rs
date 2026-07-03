use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Todo {
    pub id: u32,
    pub title: String,
    pub completed: bool,
    #[allow(dead_code)]
    #[serde(rename = "userId")]
    pub user_id: u32,
}

#[derive(Debug, Serialize)]
pub struct NewTodo {
    pub title: String,
    pub completed: bool,
    #[serde(rename = "userId")]
    pub user_id: u32,
}

#[derive(Debug, Deserialize)]
pub struct CreatedTodo {
    pub id: u32,
    pub title: String,
    #[allow(dead_code)]
    pub completed: bool,
    #[allow(dead_code)]
    #[serde(rename = "userId")]
    pub user_id: u32,
}