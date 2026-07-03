use crate::examples::*;
use request::RequestClient;

mod types;
mod demo_task;
mod examples;

fn main() {
    println!("🎉 欢迎使用 request crate 演示程序！");
    println!("----------------------------------\n");

    let client = RequestClient::new();

    example_get_with_params(&client);
    example_post_with_json(&client);
    example_post_with_form(&client);
    example_dynamic_headers(&client);
    example_demo_task();
    example_error_handling(&client);

    println!("🎉 演示程序运行完毕！");
    println!("----------------------------------");
}