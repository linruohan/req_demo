use crate::examples::*;
use crate::http_client::HttpClient;

mod types;
mod demo_task;
mod examples;
mod http_client;

#[tokio::main]
async fn main() {
    println!("🎉 欢迎使用 request crate 演示程序！");
    println!("----------------------------------\n");

    let client = HttpClient::new();

    example_get_with_params(&client).await;
    example_post_with_json(&client).await;
    example_post_with_form(&client).await;
    example_dynamic_headers(&client).await;
    example_demo_task().await;
    example_error_handling(&client).await;

    println!("🎉 演示程序运行完毕！");
    println!("----------------------------------");
}