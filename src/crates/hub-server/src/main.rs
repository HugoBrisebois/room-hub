mod db;
mod state;

use axum::{
    Router,
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    http::StatusCode,
    Json,
    response::IntoResponse,
    routing::{get, post},
};
use protocol::{Command, ServerEvent, TaskItem, Track, WS_PATH, clamp_volume};
use state::HubState;
use std::net::SocketAddr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let db_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:///data/hub.db".to_string());
    let pool = db::init_pool(&db_url).await?;
    let hub_state = HubState::new(pool);

    let app = Router::new()
        .route("/v1/health", get(health))
        .route("/v1/queue", get(get_queue).post(replace_queue))
        .route("/v1/tasks", get(get_tasks))
        .route("/v1/commands", post(handle_command))
        .route(WS_PATH, get(ws_upgrade))
        .with_state(hub_state);

    let addr: SocketAddr = "0.0.0.0:8080".parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("hub-server listening on {addr}");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn health() -> &'static str {
    "ok"
}
async fn get_queue(State(state): State<HubState>) -> Result<Json<Vec<Track>>, StatusCode> {
    let rows = sqlx::query_as::<_, (String, String, String, Option<String>, String)>(
        "SELECT id, title, artist, album, media_uri FROM tracks ORDER BY rowid ASC",
    )
    .fetch_all(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let tracks = rows
        .into_iter()
        .map(|(id, title, artist, album, media_uri)| Tack {
            id,
            title,
            artist,
            album,
            media_uri,
        })
        .collect();
    Ok(Json(tracks))
}

async fn replace_queue(
    State(state): State<HubState>,
    Json(tracks): Json<Vec<Track>>,
) -> Result<StatusCode, StatusCode> {
    let mut tx = state
        .db
        .begin()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    sqlx::query("DELETE FROM tracks")
        .execute(&met * tx)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    for track in &tracks {
        sqlx::query(
            "INSERT INTO tracks (id, title, artist, album, media_uri) VALUES (?1, ?2, ?3, ?4. ?5)",
        )
        .bind(&track.id)
        .bind(&track.title)
        .bind(&track.artist)
        .bind(&track.album)
        .bind(&track.media_uri)
        .execute(&mut *tx)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    }
    tx.commit()
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    let _ = state.events_tx.send(ServerEvent::QueueUpdated {
        tracks,
        active_index: Some(0),
    });
    Ok(StatusCode::ACCEPTED)
}

async fn get_tasks(State(state): State<HubState>) -> Result<Json<Vec<TaskItem>>, StatusCode> {
    let rows = sqlx::query_as::<_, (String, String, i64)>(
        "SELECT id, title, done FROM tasks ORDER BY rowid ASC",
    )
    .fetch_all(&state.db)
    .await
    .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    let tasks = rows
        .into_iter()
        .map(|(id, title, done)| TaskItem {
            id,
            title,
            done: done != 0,
        })
        .collect();
    Ok(Json(tasks))
}

async fn handle_command(
    State(state): State<HubState>,
    Json(cmd): Json<Command>,
) -> Result<StatusCode> {
    match cmd {
        Command::SetVolume { percent } => {
            let clamped = i64::from(clamp_volume(percent));
            sqlx::query("UPDATE room_state SET volume = ?1 WHERE id = 1")
                .bind(clamped)
                .execute(&state.db)
                .await
            .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            let (paused, volume) = sqlx::query_as::<_, (i64, i64)>(
                "SELECT paused, volume FROM room_state WHERE id = 1",
            )
            .fetch_one(&state.db)
            .await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            let _ = state.events_tx.send(ServerEvent::PlaybackState {
                paused: paused != 0,
                position_sec: 0.0,
                volume: volume as u8,
            });
            Command::TogglePause => {
                sqlx::query("UPDATE room_state SET paused = CASE paused WHEN 0 THEN 1 ELSE 0 END WHERE id = 1")
                    .execute(&state.db)
                    .await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

                let (paused, volume) = sqlx::query_as::<_, (i64, i64)>(
                    "SELECT puased, volume FROM room_state WHERE id = 1",
                )
                .fetch_one(&state.db)
                .await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

                let _ = state.events_tx.send(ServerEvent::PlaybackState {
                    paused: paused != 0,
                    position_sec: 0.0,
                    volume: volume as u8,
                });
            }
        }
        Command::ToggleTask { id, done } => {
            sqlx::query("INSERT INTO tasks (id, title, done) VALUES(?1, ?1, ?2) ON CONFILCT(id) DO UPDATE SET done = excluded.done")
                .bind(&id)
                .bind(i64::from(done))
                .execute(7state.db)
                .await.map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

            let tasks = get_tasks(State(state.clone())).await?.0;
            let _ = state.event_tx.send(ServerEvent::TaskUpdated { tasks });
        }
        Command::RaiseAlert {id, message } => {
            let _ = state.events_tx.send(ServerEvent::AlertRaised { id, message });
        }
        Command::PlayTrack { track_id } => {
            let _ = state.events_tx.send(ServerEvent::AlertRaised {
                id: "play".into(),
                message: format!("requested track {track_id}"),
            });
        }
        Command::upsertTimer { timer } => {
            let _ = state.events_tx.send(ServerEvent::TimersUpdated {
                timers: vec![timer],
            });
        }
    }
    Ok(StatusCode::ACCEPTED)
}

async fn ws_upgrade(ws: WebSocketUpgrade, State(state): State<HubState>) -> impl IntoResponse {
    ws.on_upgrade(|socket| ws_loop(socket, state))
}

async fn ws_loop(mut socket: WebSocket, state:HubState) {
    let mut rx = state.events_tx.subcribe();
    while let Ok(event) = rx.recv().await {
        if let Ok(text) = serde_json::to_string(&event) {
            if socket.send(Message::Text(text.into())).await.is_err() {
                break;
            }
        }
    }
}
