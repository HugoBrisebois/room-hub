use serde::{Deserialize, Serialize};

pub const WS_PATH: &str = "/ws";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub media_uri: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TaskItem {
    pub id: String,
    pub title: String,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TimerSpec {
    pub id: String,
    pub label: String,
    pub remaining_sec: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Command {
    PlayTrack { track_id: String },
    TogglePause,
    SetVolume { percent: u8 },
    UpsertTimer { timer: TimerSpec },
    ToggleTask { id: String, done: bool },
    RaiseAlert { id: String, message: String },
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
    TasksUpdated {
        tasks: Vec<TaskItem>,
    },
    TimersUpdated {
        timers: Vec<TimerSpec>,
    },
    AlertRaised {
        id: String,
        message: String,
    },
}

pub fn clamp_volume(percent: u8) -> u8 {
    percent.min(100)
}

/// Unified client call descriptor so every module uses one send path.
pub enum HubCall {
    GetHealth,
    GetQueue,
    GetTasks,
    SendCommand(Command),
}

impl HubCall {
    pub fn method_and_path(&self) -> (&'static str, &'static str) {
        match self {
            Self::GetHealth => ("GET", "/v1/health"),
            Self::GetQueue => ("GET", "/v1/queue"),
            Self::GetTasks => ("GET", "/v1/tasks"),
            Self::SendCommand(_) => ("POST", "/v1/commands"),
        }
    }
}
