use crate::demo_task::DemoTask;
use crate::types::Todo;
use request::{Client, json, RequestClient};
use serde_json::Value;

pub async fn example_get_with_params(client: &RequestClient) {
    println!("📡 示例1: 使用 RequestClient 发送 GET 请求（带 params）");
    match client.get::<Vec<Todo>>("https://jsonplaceholder.typicode.com/todos", json!({ "_limit": "5" }), json!(null), json!(null), json!(null)).await {
        Ok(todos) => {
            println!("✅ 成功！获取到 {} 条Todo:", todos.len());
            for todo in todos {
                println!("   - {}: {}", todo.id, todo.title);
            }
        }
        Err(e) => println!("❌ 失败:\n{}", e),
    }
    println!();
}

pub async fn example_post_with_json(client: &RequestClient) {
    println!("📡 示例2: 使用 RequestClient 发送 POST 请求（带 json）");
    let new_todo = json!({
        "title": "学习 Rust 编程",
        "completed": false,
        "userId": 1,
    });
    match client.post::<Value>("https://jsonplaceholder.typicode.com/todos", new_todo, json!(null), json!(null)).await {
        Ok(created) => {
            println!("✅ 成功！创建的Todo ID: {}", created["id"]);
            println!("   标题: {}", created["title"]);
        }
        Err(e) => println!("❌ 失败:\n{}", e),
    }
    println!();
}

pub async fn example_post_with_form(client: &RequestClient) {
    println!("📡 示例3: 使用 RequestClient 发送 POST 请求（带 form data）");
    let form_data = json!({
        "name": "张三",
        "email": "zhangsan@example.com",
    });
    match client.post::<Value>("https://httpbin.org/post", json!(null), form_data, json!(null)).await {
        Ok(response) => {
            println!("✅ 成功！响应内容:");
            println!("{}", serde_json::to_string_pretty(&response).unwrap());
        }
        Err(e) => println!("❌ 失败:\n{}", e),
    }
    println!();
}

pub async fn example_dynamic_headers() {
    println!("📡 示例4: 请求时动态修改 headers");
    let client_with_header = RequestClient::default().header("X-Custom-Header", "test-value");
    match client_with_header.get::<Value>("https://httpbin.org/headers", json!(null), json!(null), json!(null), json!(null)).await {
        Ok(response) => {
            println!("✅ 成功！响应内容:");
            println!("{}", serde_json::to_string_pretty(&response).unwrap());
        }
        Err(e) => println!("❌ 失败:\n{}", e),
    }
    println!();
}

pub async fn example_with_cookies() {
    println!("📡 示例5: 请求时携带 cookies");
    let client_with_cookie = RequestClient::default()
        .cookie("session_id", "abc123")
        .cookie("token", "xyz789");
    match client_with_cookie.get::<Value>("https://httpbin.org/cookies", json!(null), json!(null), json!(null), json!(null)).await {
        Ok(response) => {
            println!("✅ 成功！服务端收到的 cookies:");
            println!("{}", serde_json::to_string_pretty(&response).unwrap());
        }
        Err(e) => println!("❌ 失败:\n{}", e),
    }
    println!();
}

pub async fn example_demo_task() {
    println!("📡 示例6: 使用 DemoTask（实现 Client trait）");
    let demo_task = DemoTask::new();

    match demo_task.get_todo(1).await {
        Ok(todo) => {
            println!("✅ 获取Todo成功！");
            println!("   ID: {}", todo.id);
            println!("   标题: {}", todo.title);
            println!("   状态: {}", if todo.completed { "已完成" } else { "未完成" });
        }
        Err(e) => println!("❌ 失败:\n{}", e),
    }

    match demo_task.create_todo("完成项目报告").await {
        Ok(created) => {
            println!("✅ 创建Todo成功！ID: {}", created.id);
        }
        Err(e) => println!("❌ 失败:\n{}", e),
    }
    println!();
}

pub async fn example_error_handling(client: &RequestClient) {
    println!("📡 示例7: 演示错误信息（请求不存在的资源）");
    match client.get::<Todo>("https://jsonplaceholder.typicode.com/todos/99999", json!(null), json!(null), json!(null), json!(null)).await {
        Ok(_) => println!("✅ 请求成功（预期会失败）"),
        Err(e) => {
            println!("❌ 失败（符合预期）:");
            println!("   URL: {:?}", e.url);
            println!("   状态码: {:?}", e.status_code);
            println!("   错误信息: {}", e.message);
        }
    }
    println!();
}