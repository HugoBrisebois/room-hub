use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use hub_server::{build_router, db, state::HubState};
use protocol::Track;
use tempfile::TempDir;
use tower::ServiceExt;

#[tokio::test]
async fn db_and_http_preflight_pass() {
    let dir = TempDir::new().unwrap();
    let db_url = format!("sqlite://{}/test.db", dir.path().display());

    let pool = db::init_pool(&db_url).await.expect("DB init failed");
    let state = HubState::new(pool);
    let app = build_router(state);

    let health_resp = app
        .clone()
        .oneshot(Request::get("/v1/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(health_resp.status(), StatusCode::OK);

    let tracks = vec![Track {
        id: "t1".into(),
        title: "Track One".into(),
        artist: "Artist".into(),
        album: None,
        media_uri: "/mnt/nas-music/track1.flac".into(),
    }];

    let put_resp = app
        .clone()
        .oneshot(
            Request::put("/v1/queue")
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&tracks).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(put_resp.status(), StatusCode::ACCEPTED);

    let get_resp = app
        .oneshot(Request::get("/v1/queue").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(get_resp.status(), StatusCode::OK);
    let body = to_bytes(get_resp.into_body(), usize::MAX).await.unwrap();
    let received_tracks: Vec<Track> = serde_json::from_slice(&body).unwrap();
    assert_eq!(received_tracks, tracks);
}
