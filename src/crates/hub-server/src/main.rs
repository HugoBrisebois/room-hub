use hub_server::{build_router, db, state::HubState};
use std::net::SocketAddr;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let db_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:///data/hub.db".to_string());
    let pool = db::init_pool(&db_url).await?;
    let _app = build_router(HubState::new(pool));

    let hub_state = run_preflight(&db_url).await?; // stops boot on any [Fail]
    let app = build_router(hub_state);
    let addr: SocketAddr = "0.0.0.0:8080".parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    println!("[BOOT] hub-server listening on {addr}");
    axum::serve(listener, app).await?;
    Ok(())
}

async fn run_preflight(database_url: &str) -> Result<HubState, sqlx::Error> {
    let pool = db::init_pool(database_url).await?;
    let _: i64 = sqlx::query_scalar("SELECT 1").fetch_one(&pool).await?;
    Ok(HubState::new(pool))
}
