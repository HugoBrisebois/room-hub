use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};
use std::str::FromStr;

pub async fn init_pool(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    let opts = SqliteConnectOptions::from_str(database_url)?
        .create_if_missing(true)
        .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
        .synchronous(sqlx::sqlite::SqliteSynchronous::Normal);

    let pool = SqlitePool::connect_with(opts).await?;

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS tracks (
        id TEXT PRIMARY KEY,
        title TEXT NOT NULL,
        artist TEXT NOT NULL,
        album TEXT NOT NULL,
        media_uri TEXT NOT NULL,
        );
        CREATE TABLE IF NOT EXISTS tasks (
        id TEXT PRIMARY KEY,
        title TEXT NOT NULL,
        done INTEGER NOT NULL DEFAULT 0
        );
        CREATE TABLE IF NOT EXISTS room_state (
        id INTEGER RIMARY KEY CHECK (id = 1),
        active_index INTEGER,
        pause INTEGER NOT NILL DEFAULT 0,
        volume INTEGER NOT NULL DEFAULT 90
        );
        INSERT OR IGNORE INTO room_state (id, active_index, paused, volume)
        VALUES(1, NULL, 0, 90);
        "#,
    )
    .execute(&pool)
    .await?;

    Ok(pool)
}
