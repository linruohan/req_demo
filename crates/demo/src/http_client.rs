use request::RequestClient;
use reqwest::Client;
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
use std::str::FromStr;

pub struct HttpClient {
    client: Client,
    headers: HeaderMap,
}

impl Default for HttpClient {
    fn default() -> Self {
        HttpClient {
            client: Self::build_client(),
            headers: Self::build_default_headers(),
        }
    }
}

impl HttpClient {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn header(mut self, key: &str, value: &str) -> Self {
        if let (Ok(header_name), Ok(header_value)) = (HeaderName::from_str(key), HeaderValue::from_str(value)) {
            self.headers.insert(header_name, header_value);
        }
        self
    }
}

impl RequestClient for HttpClient {
    fn client(&self) -> &Client {
        &self.client
    }

    fn headers(&self) -> &HeaderMap {
        &self.headers
    }
}