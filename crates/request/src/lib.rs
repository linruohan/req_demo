#![allow(async_fn_in_trait)]

pub mod client;
pub mod error;

pub use client::{Client, RequestClient, new_client};
pub use error::RequestError;
pub use serde_json::json;