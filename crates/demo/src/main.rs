use request::RequestClient;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
struct IpInfo {
    #[serde(rename = "origin")]
    ip: String,
}

#[derive(Debug, Deserialize)]
struct Todo {
    id: u32,
    title: String,
    completed: bool,
    #[allow(dead_code)]
    #[serde(rename = "userId")]
    user_id: u32,
}

#[derive(Debug, Serialize)]
struct NewTodo {
    title: String,
    completed: bool,
    #[serde(rename = "userId")]
    user_id: u32,
}

#[derive(Debug, Deserialize)]
struct CreatedTodo {
    id: u32,
    title: String,
    #[allow(dead_code)]
    completed: bool,
    #[allow(dead_code)]
    #[serde(rename = "userId")]
    user_id: u32,
}

fn main() {
    println!("🎉 欢迎使用 request crate 演示程序！");
    println!("----------------------------------\n");

    let client = RequestClient::new()
        .with_header("User-Agent", "req_demo/0.1.0");

    println!("📡 示例1: 获取本机IP地址");
    match client.get::<IpInfo>("https://httpbin.org/ip") {
        Ok(ip_info) => {
            println!("✅ 成功！您的IP地址是: {}", ip_info.ip);
        }
        Err(e) => println!("❌ 失败: {}", e),
    }
    println!();

    println!("📡 示例2: 获取JSON数据（Todo列表）");
    match client.get::<Vec<Todo>>("https://jsonplaceholder.typicode.com/todos") {
        Ok(todos) => {
            println!("✅ 成功！获取到 {} 条Todo", todos.len());
            println!("   第一条: {}", todos[0].title);
            println!("   状态: {}", if todos[0].completed { "已完成" } else { "未完成" });
        }
        Err(e) => println!("❌ 失败: {}", e),
    }
    println!();

    println!("📡 示例3: POST请求（创建新Todo）");
    let new_todo = NewTodo {
        title: "学习 Rust 编程".to_string(),
        completed: false,
        user_id: 1,
    };

    match client.post::<CreatedTodo, NewTodo>("https://jsonplaceholder.typicode.com/todos", &new_todo) {
        Ok(created) => {
            println!("✅ 成功！创建的Todo ID: {}", created.id);
            println!("   标题: {}", created.title);
        }
        Err(e) => println!("❌ 失败: {}", e),
    }
    println!();

    println!("📡 示例4: 使用 base_url");
    let api_client = RequestClient::new()
        .with_base_url("https://jsonplaceholder.typicode.com")
        .with_header("Content-Type", "application/json");

    match api_client.get::<Todo>("/todos/1") {
        Ok(todo) => {
            println!("✅ 成功！Todo详情:");
            println!("   ID: {}", todo.id);
            println!("   标题: {}", todo.title);
        }
        Err(e) => println!("❌ 失败: {}", e),
    }
    println!();

    println!("🎉 演示程序运行完毕！");
    println!("----------------------------------");
}