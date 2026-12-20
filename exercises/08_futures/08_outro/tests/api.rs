use axum::body::Body;
use axum::http::{header::CONTENT_TYPE, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use outro_08::{app, AppState};
use serde_json::{json, Value};
use tower::ServiceExt;

/// Runs a request through the router and returns (status, parsed JSON body).
async fn send(app: Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    eprintln!("DEBUG status={status} body={bytes:?}");
    let body = if bytes.is_empty() {
        json!(null)
    } else {
        serde_json::from_slice(&bytes).unwrap()
    };
    (status, body)
}

/// Creates a ticket through the API and returns its id.
async fn create_ticket(app: &Router, title: &str, description: &str) -> u64 {
    let body = json!({ "title": title, "description": description }).to_string();
    let request = Request::post("/tickets")
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(body))
        .unwrap();
    let (status, body) = send(app.clone(), request).await;
    assert_eq!(status, StatusCode::CREATED);
    body["id"].as_u64().unwrap()
}

fn json_patch_request(uri: &str, body: &str) -> Request<Body> {
    Request::patch(uri)
        .header(CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap()
}

#[tokio::test]
async fn create_ticket_returns_201_and_full_ticket() {
    let app = app(AppState::new());
    let (status, body) = send(
        app,
        Request::post("/tickets")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(
                r#"{"title":"A title","description":"A description"}"#,
            ))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        body,
        json!({
            "id": 0,
            "title": "A title",
            "description": "A description",
            "status": "ToDo"
        })
    );
}

#[tokio::test]
async fn create_with_empty_title_returns_422() {
    let app = app(AppState::new());
    let (status, body) = send(
        app,
        Request::post("/tickets")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"title":"","description":"A description"}"#))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body.get("error").is_some());
}

#[tokio::test]
async fn create_with_malformed_json_returns_400() {
    let app = app(AppState::new());
    let (status, body) = send(
        app,
        Request::post("/tickets")
            .header(CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"title":"A title""#))
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body.get("error").is_some());
}

#[tokio::test]
async fn get_existing_ticket_returns_200() {
    let app = app(AppState::new());
    let id = create_ticket(&app, "A title", "A description").await;

    let (status, body) = send(app, Request::get(format!("/tickets/{id}")).body(Body::empty()).unwrap()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["id"], json!(id));
    assert_eq!(body["title"], "A title");
    assert_eq!(body["status"], "ToDo");
}

#[tokio::test]
async fn get_missing_ticket_returns_404() {
    let app = app(AppState::new());
    let (status, body) = send(
        app,
        Request::get("/tickets/0").body(Body::empty()).unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.get("error").is_some());
}

#[tokio::test]
async fn patch_title_returns_updated_ticket() {
    let app = app(AppState::new());
    let id = create_ticket(&app, "A title", "A description").await;

    let (status, body) = send(
        app,
        json_patch_request(
            &format!("/tickets/{id}"),
            r#"{"title":"A better title"}"#,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["title"], "A better title");
    assert_eq!(body["description"], "A description");
    assert_eq!(body["status"], "ToDo");
}

#[tokio::test]
async fn patch_status_returns_updated_ticket() {
    let app = app(AppState::new());
    let id = create_ticket(&app, "A title", "A description").await;

    let (status, body) = send(
        app,
        json_patch_request(&format!("/tickets/{id}"), r#"{"status":"Done"}"#),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "Done");
}

#[tokio::test]
async fn patch_missing_ticket_returns_404() {
    let app = app(AppState::new());
    let (status, body) = send(
        app,
        json_patch_request("/tickets/99", r#"{"status":"Done"}"#),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(body.get("error").is_some());
}

#[tokio::test]
async fn patch_invalid_status_returns_422() {
    let app = app(AppState::new());
    let id = create_ticket(&app, "A title", "A description").await;

    let (status, body) = send(
        app,
        json_patch_request(&format!("/tickets/{id}"), r#"{"status":"NotAStatus"}"#),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body.get("error").is_some());
}
