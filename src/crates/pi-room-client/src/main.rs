use pi_room_client::HubClient;
use protocol::Command;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let hub = HubClient::new("http://127.0.0.1:8080");
    let _tracks = hub.queue().await?;
    hub.command(&Command::TogglePause).await?;
    Ok(())
}
