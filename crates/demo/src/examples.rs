use crate::demo_task::DemoTask;
use crate::types::{CreatedTodo, NewTodo, Todo};
use request::RequestClient;
use std::collections::HashMap;

pub async fn example_get_with_params(client: &RequestClient) {
    println!("📡 示例1: 使用 RequestClient 发送 GET 请求（带 params）");
    match client.get("https://jsonplaceholder.typicode.com/todos").param("_limit", "5").send::<Vec<Todo>>().await {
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
    let new_todo = NewTodo {
        title: "学习 Rust 编程".to_string(),
        completed: false,
        user_id: 1,
    };
    match client.post("https://jsonplaceholder.typicode.com/todos").json(&new_todo).send::<CreatedTodo>().await {
        Ok(created) => {
            println!("✅ 成功！创建的Todo ID: {}", created.id);
            println!("   标题: {}", created.title);
        }
        Err(e) => println!("❌ 失败:\n{}", e),
    }
    println!();
}

pub async fn example_post_with_form(client: &RequestClient) {
    println!("📡 示例3: 使用 RequestClient 发送 POST 请求（带 form data）");
    let mut form_data = HashMap::new();
    form_data.insert("name".to_string(), "张三".to_string());
    form_data.insert("email".to_string(), "zhangsan@example.com".to_string());
    match client.post("https://httpbin.org/post").form(form_data).send_text().await {
        Ok(response) => {
            println!("✅ 成功！响应内容:");
            println!("{}", response);
        }
        Err(e) => println!("❌ 失败:\n{}", e),
    }
    println!();
}

pub async fn example_dynamic_headers(client: &RequestClient) {
    println!("📡 示例4: 请求时动态修改 headers");
    match client.get("https://httpbin.org/headers").header("X-Custom-Header", "test-value").send_text().await {
        Ok(response) => {
            println!("✅ 成功！响应内容:");
            println!("{}", response);
        }
        Err(e) => println!("❌ 失败:\n{}", e),
    }
    println!();
}

pub async fn example_demo_task() {
    println!("📡 示例5: 使用 DemoTask（封装 RequestClient）");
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
    println!("📡 示例6: 演示错误信息（请求不存在的资源）");
    match client.get("https://jsonplaceholder.typicode.com/todos/99999").send::<Todo>().await {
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