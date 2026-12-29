use protocol::{Command, HubCall, ServerEvent, TaskItem, Track};
use reqwest::Client;
use serde::de::DeserializeOwned;

pub struct HubClient {
    base_url: String,
    http: Client,
}

impl HubClient {
    pub fn new(base_ud: impl Into<string>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http: Client::new(),
        }
    }
}
