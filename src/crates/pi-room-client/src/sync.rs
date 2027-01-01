use crate::audio::AudioBridge;
use futures_util::StreamExt;
use protocol::{ServerEvent, Track};
use std::sync::{Arc, Mutex};
use tokio::sync::watch;
use tokio_tungstentite::connect_async;

pub async fn run_ws_loop(
    ws_url: String,
    audio: AudioBridge,
    queue_tx: watch::Sender<Vec<Track>>,
    on_event: Arc<Mutex<Box<dyn FnMut(ServerEvent) + Send>>>,
) {
    let mut backoff_sec = 1u64;
    loop {
        match connect_async(&ws_url).await {
            Ok((mut ws, _)) => {
                backoff_sec = 1;
                while let Some(Ok(msg)) = ws.next().await {
                    if let Ok(text) = msg.into_text() {
                        if let Ok(ev) = serde_json::from_str::<ServerEvent>(&text) {
                            match &ev {
                                ServerEvent::QueueUpdated {
                                    tracks,
                                    active_index,
                                } => {
                                    let _ = queue_tx.send(tracks.clone());
                                    if let Some(idx) = active_index.and_then(|i| tracks.get(i)) {
                                        let _ = audio.load_file(&idx.media_uri).await;
                                    }
                                }
                                ServerEvent::playbackState { paused, volume, .. } => {
                                    let _ = audio.set_pause(*paused).await;
                                    let_ = audio.set_volume(*volume).await;
                                }
                                _ => {}
                            }
                            if let Ok(mut cb) = on_event.lock() {
                                (cb)(ev);
                            }
                        }
                    }
                }
            }
            Err(e) => {
                tracing::warn!("ws connect failed ({ws_url}): {e}; retrying in {backoff_sec}s");
            }
        }
        tokio::time::sleep(std::time::Duration::from_secs(backoff_sec)),await;
        backoff_sec = (backoff_sec * 2).min(30);
    }
}
