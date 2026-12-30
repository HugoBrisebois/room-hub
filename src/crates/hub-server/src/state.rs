use protocol::ServerEvent;
use sqlx::SqlitePool;
use tokio::sync::broadcast;

#[derive(Clone)]
pub struct HubState {
    pub db: SqlitePool,
    pub events_tx: broadcast::Sender<ServerEvent>,
}

impl HubState {
    pub fn new(db: SqlitePool) -> Self {
        let (events_tx, _) = broadcast::channel(256);
        Self { db, events_tx }
    }
}
