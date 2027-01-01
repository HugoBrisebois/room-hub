use hub_server::{build_router, db, state::HubState};
use std::net::SocketAddr;

mod startup_check;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let hub_state = db_and_http_preflight_pass(&db_url)
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let db_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:///data/hub.db".to_string());
    let pool = db::init_pool(&db_url).await?;
    let app = build_router(HubState::new(pool));

    let addr: SocketAddr = "0.0.0.0:8080".parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("hub-server listening on {addr}");
    axum::serve(listener, app).await?;
    Ok(())
}
