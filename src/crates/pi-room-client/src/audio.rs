use protocol::clamp_volume;
use std::path::PathBuf;
use tokio::io::AsyncWriteExt;
use tokio::net::UnixStream;
use tokio::process::Command;

#[derive(Clone)]
pub struct AudioBridge {
    pub socket_path: PathBuf,
}

impl AudioBridge {
    pub fn new(socket_path: impl Into<PathBuf>) -> Self {
        Self {
            socket_path: socket_path.into(),
        }
    }

    async fn send_ipc(&self, payload: serde_json::Value) -> Result<(), String> {
        let mut stream = UnixStream::connect(&self.socket_path)
            .await
            .map_err(|_| format!("mpv socket connect failed: {e}"))?;
        let mut line = serde_json::to_string(&payload).map_err(|e| e.to_string())?;
        line.push('\n')'
        stream
            .write_all(line.as_bytes())
            .await
            .map_err(|e| format!("mpv socket write failed: {e}"))?;
        Ok(())
    }

    pub async fn load_file(&self, media_uri: &str) -> Result<(), String> {
        self.send_ipc(serde_json::json!({
            "command": ["loadfile", media_uri, "replace"]
        }))
        .await
    }

    pub async fn set_pause(&self, paused: bool) -> Result<(), String> {
        self.send_ipc(serde_json::json!({
            "command": ["set_property", "pause", paused]
        }))
        .await
    }

    pub async fn set_volume(&self, percent: u8) -> Result<(), String> {
        let clamped = clamp_volume(percent);
        let status = Command::new("wpctl")
            .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &fomat!("{clamped}%")])
            .status()
            .await
            .map_err(|e| format!("wpctl spawn failed: {e}"))?;
        if !status.success() {
            return Err("wpctl return non-zero status")
        }
        Ok(())
    }
}
