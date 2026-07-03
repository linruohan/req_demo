use reqwest::StatusCode;
use std::fmt;

#[derive(Debug)]
pub struct RequestError {
    pub message: String,
    pub status_code: Option<StatusCode>,
    pub url: Option<String>,
    pub cause: Option<String>,
    pub response_text: Option<String>,
}

impl RequestError {
    pub fn new(message: String) -> Self {
        RequestError {
            message,
            status_code: None,
            url: None,
            cause: None,
            response_text: None,
        }
    }

    pub fn with_status_code(message: String, status_code: StatusCode) -> Self {
        RequestError {
            message,
            status_code: Some(status_code),
            url: None,
            cause: None,
            response_text: None,
        }
    }

    pub fn with_url(mut self, url: &str) -> Self {
        self.url = Some(url.to_string());
        self
    }

    pub fn with_cause(mut self, cause: &str) -> Self {
        self.cause = Some(cause.to_string());
        self
    }

    pub fn with_response_text(mut self, text: &str) -> Self {
        self.response_text = Some(text.to_string());
        self
    }
}

impl fmt::Display for RequestError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut output = String::new();
        if let Some(url) = &self.url {
            output.push_str(&format!("URL: {}\n", url));
        }
        if let Some(code) = self.status_code {
            output.push_str(&format!("Status: {}\n", code));
        }
        output.push_str(&format!("Error: {}", self.message));
        if let Some(cause) = &self.cause {
            output.push_str(&format!("\nCause: {}", cause));
        }
        if let Some(text) = &self.response_text {
            output.push_str(&format!("\nResponse: {}", text));
        }
        write!(f, "{}", output)
    }
}

impl std::error::Error for RequestError {}