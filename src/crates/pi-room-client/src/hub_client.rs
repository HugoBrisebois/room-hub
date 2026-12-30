use protocol::{Command, HubCall, ServerEvent, TaskItem, Track};
use reqwest::Client;
use serde::de::DeserializeOwned;

pub struct HubClient {
    base_url: String,
    http: Client,
}

impl HubClient {
    pub fn new(base_url: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into().trim_end_matches('/').to_string(),
            http: Client::new(),
        }
    }

    async fn call_json<T: DeserializeOwned>(&self, call: HubCall) -> Result<T, reqwest::Error> {
        let (method, path) = call.method_and_path();
        let url = format!("{}{path}", self.base_url);
        let req = match method {
            "GET" => self.http.get(url),
            "POST" => self.http.post(url),
            _ => unreachable!(),
        };
        let req = match &call {
            HubCall::SendCommand(cmd) => req.json(cmd),
            _ => req,
        };
        req.send().await?.error_for_status()?.json::<T>().await
    }

    pub async fn queue(&self) -> Result<Vec<Track>, reqwest::Error> {
        self.call_json(HubCall::GetQueue).await
    }

    pub async fn tasks(&self) -> Result<Vec<TaskItem>, reqwest::Error> {
        self.call_json(HubCall::GetTasks).await
    }

    pub async fn command(&self, cmd: &Command) -> Result<(), reqwest::Error> {
        let (method, path) = HubCall::SendCommand(cmd.clone()).method_and_path();
        let url = format!("{}{path}", self.base_url);
        self.http
            .request(method.parse().unwrap(), url)
            .json(cmd)
            .send()
            .await?
            .error_for_status()?;
        Ok(())
    }
}

pub fn parse_ws_event(raw: &str) -> Result<ServerEvent, serde_json::Error> {
    serde_json::from_str(raw)
}
