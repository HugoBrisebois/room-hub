use serde::{Deserialize, Serialize};

pub const API_WS_PATH: &str = "/ws";
pub const API_QUEUE_PATH: &str = "/v1/queue";
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Track {
    pub id: String,
    pub title: String,
    // path under mnt/nas-music or HTTP range URL from hub-server
    pub media_uri: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientCommand {
    PlayTrack { track_id: String },
    TogglePause,
    SetVolume { percent: u8 },
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ServerEvent {
    QueueUpdated {
        tracks: Vec<Track>,
        active_index: Option<usize>,
    },
    PlaybackState {
        paused: bool,
        position_sec: f64,
        volume: u8,
    },
}

pub fn clamp_volume(percent: u8) -> u8 {
    percent.min(100)
}
