# Ticket Management REST API Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build an asynchronous REST API (axum + tokio) exposing create / retrieve / patch over the course's `TicketStore`.

**Architecture:** A self-contained library crate at `exercises/08_futures/08_outro`. It reuses the validated `ticket_fields` newtypes and defines `data.rs` (domain + JSON DTOs), `store.rs` (`TicketStore`, `TicketId`), `error.rs` (`AppError` → responses), and `lib.rs` (Router, `AppState`, handlers, `run()`). State is an `Arc<tokio::sync::RwLock<TicketStore>>` shared via axum's `State` extractor; reads take a read lock, writes a write lock. Integration tests drive the Router directly with `tower::ServiceExt::oneshot` — no port bound.

**Tech Stack:** Rust 2021, axum 0.8, tokio 1, serde/serde_json, ticket_fields (path dep), tower + http-body-util (dev).

**Spec:** `docs/superpowers/specs/2026-08-12-ticket-management-rest-api-design.md`

**Working directory for all commands:** the crate root `exercises/08_futures/08_outro`. The shell resets cwd between commands, so prefix with `cd /home/lqw/mygit/100-exercises-to-learn-rust/exercises/08_futures/08_outro &&`.

---

### Task 0: Baseline build check

**Files:** none

- [ ] **Step 1: Confirm the crate builds as-is**

Run:
```bash
cd /home/lqw/mygit/100-exercises-to-learn-rust/exercises/08_futures/08_outro && cargo build
```
Expected: builds successfully (only `tokio` dep today). This confirms the toolchain and workspace are healthy before adding dependencies.

---

### Task 1: Add `AsRef<str>` accessors to `ticket_fields` newtypes

The `ticket_fields` newtypes (`TicketTitle`, `TicketDescription`) expose no way to read the inner `String`. The API must serialize them in JSON responses, so we add a read accessor. This is purely additive and harmless to other exercises.

**Files:**
- Modify: `helpers/ticket_fields/src/title.rs`
- Modify: `helpers/ticket_fields/src/description.rs`

- [ ] **Step 1: Write the failing tests**

Append inside the existing `mod tests` of `helpers/ticket_fields/src/title.rs`:

```rust
    #[test]
    fn test_as_ref() {
        let title = TicketTitle::try_from("A title").unwrap();
        assert_eq!(title.as_ref(), "A title");
    }
```

Append inside the existing `mod tests` of `helpers/ticket_fields/src/description.rs`:

```rust
    #[test]
    fn test_as_ref() {
        let description = TicketDescription::try_from("A description").unwrap();
        assert_eq!(description.as_ref(), "A description");
    }
```

- [ ] **Step 2: Run to verify they fail**

Run: `cd /home/lqw/mygit/100-exercises-to-learn-rust && cargo test -p ticket_fields`
Expected: FAIL — `no method named `as_ref` found` for the type.

- [ ] **Step 3: Implement the accessors**

Add to `helpers/ticket_fields/src/title.rs`, after the `TryFrom<&str>` impl (before `fn validate`):

```rust
impl AsRef<str> for TicketTitle {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
```

Add the analogous impl to `helpers/ticket_fields/src/description.rs`:

```rust
impl AsRef<str> for TicketDescription {
    fn as_ref(&self) -> &str {
        &self.0
    }
}
```

- [ ] **Step 4: Run to verify they pass**

Run: `cd /home/lqw/mygit/100-exercises-to-learn-rust && cargo test -p ticket_fields`
Expected: PASS (all tests green).

- [ ] **Step 5: Commit**

```bash
cd /home/lqw/mygit/100-exercises-to-learn-rust && git add helpers/ticket_fields/src/title.rs helpers/ticket_fields/src/description.rs && git commit -m "feat(ticket_fields): add AsRef<str> accessors for serialization"
```

---

### Task 2: Add dependencies to Cargo.toml

**Files:**
- Modify: `exercises/08_futures/08_outro/Cargo.toml`

- [ ] **Step 1: Rewrite the manifest**

Replace the entire `exercises/08_futures/08_outro/Cargo.toml` with:

```toml
[package]
name = "outro_08"
version = "0.1.0"
edition = "2021"

[dependencies]
axum = "0.8"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
ticket_fields = { path = "../../../helpers/ticket_fields" }
tokio = { version = "1", features = ["full"] }

[dev-dependencies]
http-body-util = "0.1"
tower = { version = "0.5", features = ["util"] }
```

- [ ] **Step 2: Resolve and check**

Run: `cd /home/lqw/mygit/100-exercises-to-learn-rust/exercises/08_futures/08_outro && cargo build`
Expected: builds; Cargo.lock at the repo root gains `axum`, `serde`, etc. (first build is slow — axum/hyper compile).

- [ ] **Step 3: Commit**

```bash
cd /home/lqw/mygit/100-exercises-to-learn-rust && git add exercises/08_futures/08_outro/Cargo.toml Cargo.lock && git commit -m "chore(08_outro): add axum/serde deps for REST API"
```

---

### Task 3: `store` module — `TicketStore`, `TicketId`

**Files:**
- Create: `exercises/08_futures/08_outro/src/store.rs`

- [ ] **Step 1: Write the tests first**

Create `exercises/08_futures/08_outro/src/store.rs` containing only the test module first:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Status, TicketDraft};

    #[test]
    fn add_and_get_ticket() {
        let mut store = TicketStore::new();
        let draft = TicketDraft {
            title: "A title".try_into().unwrap(),
            description: "A description".try_into().unwrap(),
        };
        let id = store.add_ticket(draft);
        let ticket = store.get(id).unwrap();
        assert_eq!(ticket.id, id);
        assert_eq!(ticket.status, Status::ToDo);
    }

    #[test]
    fn get_missing_ticket_returns_none() {
        let store = TicketStore::new();
        assert!(store.get(TicketId::from(0)).is_none());
    }

    #[test]
    fn ticket_id_conversions() {
        let id = TicketId::from(42);
        assert_eq!(id.into_inner(), 42);
    }
}
```

- [ ] **Step 2: Run to verify it fails (does not compile)**

Run: `cd /home/lqw/mygit/100-exercises-to-learn-rust/exercises/08_futures/08_outro && cargo test`
Expected: FAIL to compile — `TicketStore`, `TicketId`, and `crate::data::TicketDraft` don't exist yet.

- [ ] **Step 3: Implement the store**

Write the full `exercises/08_futures/08_outro/src/store.rs`:

```rust
use crate::data::{Status, Ticket, TicketDraft};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct TicketId(u64);

impl TicketId {
    /// Returns the underlying numeric id, for JSON serialization.
    pub fn into_inner(self) -> u64 {
        self.0
    }
}

impl From<u64> for TicketId {
    fn from(value: u64) -> Self {
        Self(value)
    }
}

#[derive(Clone)]
pub struct TicketStore {
    tickets: BTreeMap<TicketId, Ticket>,
    counter: u64,
}

impl TicketStore {
    pub fn new() -> Self {
        Self {
            tickets: BTreeMap::new(),
            counter: 0,
        }
    }

    pub fn add_ticket(&mut self, ticket: TicketDraft) -> TicketId {
        let id = TicketId(self.counter);
        self.counter += 1;
        let ticket = Ticket {
            id,
            title: ticket.title,
            description: ticket.description,
            status: Status::ToDo,
        };
        self.tickets.insert(id, ticket);
        id
    }

    pub fn get(&self, id: TicketId) -> Option<&Ticket> {
        self.tickets.get(&id)
    }

    pub fn get_mut(&mut self, id: TicketId) -> Option<&mut Ticket> {
        self.tickets.get_mut(&id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::data::{Status, TicketDraft};

    #[test]
    fn add_and_get_ticket() {
        let mut store = TicketStore::new();
        let draft = TicketDraft {
            title: "A title".try_into().unwrap(),
            description: "A description".try_into().unwrap(),
        };
        let id = store.add_ticket(draft);
        let ticket = store.get(id).unwrap();
        assert_eq!(ticket.id, id);
        assert_eq!(ticket.status, Status::ToDo);
    }

    #[test]
    fn get_missing_ticket_returns_none() {
        let store = TicketStore::new();
        assert!(store.get(TicketId::from(0)).is_none());
    }

    #[test]
    fn ticket_id_conversions() {
        let id = TicketId::from(42);
        assert_eq!(id.into_inner(), 42);
    }
}
```

- [ ] **Step 4: Run to verify**

Run: `cd /home/lqw/mygit/100-exercises-to-learn-rust/exercises/08_futures/08_outro && cargo test`
Expected: FAIL to compile — `crate::data` module doesn't exist yet (next task creates it). This is expected; proceed to Task 4 and re-run after.

---

### Task 4: `data` module — domain types + JSON DTOs

**Files:**
- Create: `exercises/08_futures/08_outro/src/data.rs`

- [ ] **Step 1: Write the tests first**

Create `exercises/08_futures/08_outro/src/data.rs` containing only:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::TicketId;

    #[test]
    fn ticket_response_matches_ticket() {
        let ticket = Ticket {
            id: TicketId::from(7),
            title: "A title".try_into().unwrap(),
            description: "A description".try_into().unwrap(),
            status: Status::InProgress,
        };
        let response = TicketResponse::from(ticket);
        assert_eq!(response.id, 7);
        assert_eq!(response.title, "A title");
        assert_eq!(response.description, "A description");
        assert_eq!(response.status, Status::InProgress);
    }
}
```

- [ ] **Step 2: Run to verify it fails**

Run: `cd /home/lqw/mygit/100-exercises-to-learn-rust/exercises/08_futures/08_outro && cargo test`
Expected: FAIL to compile — `Ticket`, `TicketResponse`, `Status` undefined.

- [ ] **Step 3: Implement the data types**

Write the full `exercises/08_futures/08_outro/src/data.rs`:

```rust
use crate::store::TicketId;
use serde::{Deserialize, Serialize};
use ticket_fields::{TicketDescription, TicketTitle};

#[derive(Clone, Debug, PartialEq)]
pub struct Ticket {
    pub id: TicketId,
    pub title: TicketTitle,
    pub description: TicketDescription,
    pub status: Status,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TicketDraft {
    pub title: TicketTitle,
    pub description: TicketDescription,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TicketPatch {
    pub id: TicketId,
    pub title: Option<TicketTitle>,
    pub description: Option<TicketDescription>,
    pub status: Option<Status>,
}

#[derive(Clone, Debug, Copy, PartialEq, Eq, Serialize)]
pub enum Status {
    ToDo,
    InProgress,
    Done,
}

/// JSON payload for `POST /tickets`.
#[derive(Debug, Deserialize)]
pub struct CreateTicketRequest {
    pub title: String,
    pub description: String,
}

/// JSON payload for `PATCH /tickets/:id`. Every field is optional.
#[derive(Debug, Deserialize)]
pub struct PatchTicketRequest {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
}

/// JSON representation of a ticket returned by the API.
#[derive(Debug, Serialize)]
pub struct TicketResponse {
    pub id: u64,
    pub title: String,
    pub description: String,
    pub status: Status,
}

impl From<Ticket> for TicketResponse {
    fn from(ticket: Ticket) -> Self {
        Self {
            id: ticket.id.into_inner(),
            title: ticket.title.as_ref().to_string(),
            description: ticket.description.as_ref().to_string(),
            status: ticket.status,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::TicketId;

    #[test]
    fn ticket_response_matches_ticket() {
        let ticket = Ticket {
            id: TicketId::from(7),
            title: "A title".try_into().unwrap(),
            description: "A description".try_into().unwrap(),
            status: Status::InProgress,
        };
        let response = TicketResponse::from(ticket);
        assert_eq!(response.id, 7);
        assert_eq!(response.title, "A title");
        assert_eq!(response.description, "A description");
        assert_eq!(response.status, Status::InProgress);
    }
}
```

- [ ] **Step 4: Run to verify both modules' tests pass**

Run: `cd /home/lqw/mygit/100-exercises-to-learn-rust/exercises/08_futures/08_outro && cargo test`
Expected: PASS — `store::tests` and `data::tests` all green.

- [ ] **Step 5: Commit**

```bash
cd /home/lqw/mygit/100-exercises-to-learn-rust && git add exercises/08_futures/08_outro/src/store.rs exercises/08_futures/08_outro/src/data.rs && git commit -m "feat(08_outro): add TicketStore and domain data types"
```

---

### Task 5: `error` module — `AppError` → responses

**Files:**
- Create: `exercises/08_futures/08_outro/src/error.rs`

- [ ] **Step 1: Write the tests first**

Create `exercises/08_futures/08_outro/src/error.rs` containing only:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::StatusCode;
    use http_body_util::BodyExt;

    #[tokio::test]
    async fn not_found_maps_to_404_json() {
        let response = AppError::TicketNotFound.into_response();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(&bytes[..], br#"{"error":"ticket not found"}"#);
    }

    #[tokio::test]
    async fn validation_maps_to_422() {
        let response =
            AppError::Validation("The title cannot be empty".to_string()).into_response();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
}
```

- [ ] **Step 2: Run to verify it fails**

Run: `cd /home/lqw/mygit/100-exercises-to-learn-rust/exercises/08_futures/08_outro && cargo test`
Expected: FAIL to compile — `AppError` undefined.

- [ ] **Step 3: Implement the error type**

Write the full `exercises/08_futures/08_outro/src/error.rs`:

```rust
use axum::extract::rejection::{JsonRejection, PathRejection};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    /// A request body or path parameter could not be parsed.
    Rejection(StatusCode, String),
    /// A domain value failed validation (title, description, or status).
    Validation(String),
    /// No ticket with the given id exists.
    TicketNotFound,
}

impl From<JsonRejection> for AppError {
    fn from(rejection: JsonRejection) -> Self {
        AppError::Rejection(rejection.status(), rejection.body_text())
    }
}

impl From<PathRejection> for AppError {
    fn from(rejection: PathRejection) -> Self {
        AppError::Rejection(rejection.status(), rejection.body_text())
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::Rejection(status, message) => (status, message),
            AppError::Validation(message) => (StatusCode::UNPROCESSABLE_ENTITY, message),
            AppError::TicketNotFound => (StatusCode::NOT_FOUND, "ticket not found".to_string()),
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::StatusCode;
    use http_body_util::BodyExt;

    #[tokio::test]
    async fn not_found_maps_to_404_json() {
        let response = AppError::TicketNotFound.into_response();
        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        assert_eq!(&bytes[..], br#"{"error":"ticket not found"}"#);
    }

    #[tokio::test]
    async fn validation_maps_to_422() {
        let response =
            AppError::Validation("The title cannot be empty".to_string()).into_response();
        assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
    }
}
```

- [ ] **Step 4: Run to verify**

Run: `cd /home/lqw/mygit/100-exercises-to-learn-rust/exercises/08_futures/08_outro && cargo test`
Expected: PASS — `error::tests` green.

- [ ] **Step 5: Commit**

```bash
cd /home/lqw/mygit/100-exercises-to-learn-rust && git add exercises/08_futures/08_outro/src/error.rs && git commit -m "feat(08_outro): AppError mapping to HTTP responses"
```

---

### Task 6: `lib.rs` — Router, `AppState`, handlers, `run()`

**Files:**
- Modify: `exercises/08_futures/08_outro/src/lib.rs`

- [ ] **Step 1: Replace lib.rs**

Replace the entire `exercises/08_futures/08_outro/src/lib.rs` (currently just the exercise comments) with:

```rust
// This is our last exercise. Let's go down a more unstructured path!
// Try writing an **asynchronous REST API** to expose the functionality
// of the ticket management system we built throughout the course.
// It should expose endpoints to:
//  - Create a ticket
//  - Retrieve ticket details
//  - Patch a ticket
//
// Use Rust's package registry, crates.io, to find the dependencies you need
// (if any) to build this system.

pub mod data;
pub mod error;
pub mod store;

use std::sync::Arc;

use crate::data::{CreateTicketRequest, PatchTicketRequest, Status, TicketDraft, TicketResponse};
use crate::error::AppError;
use crate::store::{TicketId, TicketStore};
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use ticket_fields::{TicketDescription, TicketTitle};
use tokio::sync::RwLock;

/// Shared state handed to every handler via the `State` extractor.
#[derive(Clone)]
pub struct AppState {
    store: Arc<RwLock<TicketStore>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            store: Arc::new(RwLock::new(TicketStore::new())),
        }
    }
}

/// Builds the application router. Exposed so tests can exercise it
/// without binding a port.
pub fn app(state: AppState) -> Router {
    Router::new()
        .route("/tickets", post(create_ticket))
        .route("/tickets/:id", get(get_ticket).patch(patch_ticket))
        .with_state(state)
}

/// Serves the API on `listener` until it is shut down.
pub async fn run(listener: tokio::net::TcpListener) -> std::io::Result<()> {
    axum::serve(listener, app(AppState::new())).await
}

async fn create_ticket(
    State(state): State<AppState>,
    Json(payload): Json<CreateTicketRequest>,
) -> Result<(StatusCode, Json<TicketResponse>), AppError> {
    let title = TicketTitle::try_from(payload.title).map_err(|e| AppError::Validation(e.to_string()))?;
    let description = TicketDescription::try_from(payload.description)
        .map_err(|e| AppError::Validation(e.to_string()))?;

    let mut store = state.store.write().await;
    let id = store.add_ticket(TicketDraft { title, description });
    let ticket = store.get(id).cloned().expect("just inserted");
    Ok((StatusCode::CREATED, Json(TicketResponse::from(ticket))))
}

async fn get_ticket(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<TicketResponse>, AppError> {
    let store = state.store.read().await;
    let ticket = store
        .get(TicketId::from(id))
        .ok_or(AppError::TicketNotFound)?;
    Ok(Json(TicketResponse::from(ticket.clone())))
}

async fn patch_ticket(
    State(state): State<AppState>,
    Path(id): Path<u64>,
    Json(payload): Json<PatchTicketRequest>,
) -> Result<Json<TicketResponse>, AppError> {
    let title = payload
        .title
        .map(|t| TicketTitle::try_from(t).map_err(|e| AppError::Validation(e.to_string())))
        .transpose()?;
    let description = payload
        .description
        .map(|d| TicketDescription::try_from(d).map_err(|e| AppError::Validation(e.to_string())))
        .transpose()?;
    let status = payload
        .status
        .map(|s| parse_status(&s).map_err(AppError::Validation))
        .transpose()?;

    let mut store = state.store.write().await;
    let ticket = store.get_mut(TicketId::from(id)).ok_or(AppError::TicketNotFound)?;
    if let Some(title) = title {
        ticket.title = title;
    }
    if let Some(description) = description {
        ticket.description = description;
    }
    if let Some(status) = status {
        ticket.status = status;
    }
    Ok(Json(TicketResponse::from(ticket.clone())))
}

/// Parses the JSON string form of a status. Unknown strings are a
/// validation error (422), not a malformed-body error.
fn parse_status(s: &str) -> Result<Status, String> {
    match s {
        "ToDo" => Ok(Status::ToDo),
        "InProgress" => Ok(Status::InProgress),
        "Done" => Ok(Status::Done),
        _ => Err(format!(
            "`{s}` is not a valid status (expected ToDo, InProgress or Done)"
        )),
    }
}
```

- [ ] **Step 2: Run tests to verify it compiles and passes**

Run: `cd /home/lqw/mygit/100-exercises-to-learn-rust/exercises/08_futures/08_outro && cargo test`
Expected: PASS — all module tests green (store, data, error).

- [ ] **Step 3: Commit**

```bash
cd /home/lqw/mygit/100-exercises-to-learn-rust && git add exercises/08_futures/08_outro/src/lib.rs && git commit -m "feat(08_outro): wire up axum Router with create/get/patch handlers"
```

---

### Task 7: Integration tests — end-to-end over the Router

**Files:**
- Create: `exercises/08_futures/08_outro/tests/api.rs`

- [ ] **Step 1: Write the integration test suite**

Create `exercises/08_futures/08_outro/tests/api.rs`:

```rust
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
```

- [ ] **Step 2: Run the full suite**

Run: `cd /home/lqw/mygit/100-exercises-to-learn-rust/exercises/08_futures/08_outro && cargo test`
Expected: PASS — all 9 integration tests + module tests green. Each test in `tests/api.rs` builds a fresh `AppState`, so they are independent.

- [ ] **Step 3: Commit**

```bash
cd /home/lqw/mygit/100-exercises-to-learn-rust && git add exercises/08_futures/08_outro/tests/api.rs && git commit -m "test(08_outro): integration tests for ticket REST API"
```

---

### Task 8: Final verification

**Files:** none

- [ ] **Step 1: Run the exercise's full test suite one more time**

Run: `cd /home/lqw/mygit/100-exercises-to-learn-rust/exercises/08_futures/08_outro && cargo test`
Expected: PASS.

- [ ] **Step 2: Confirm nothing else in the workspace broke**

Run: `cd /home/lqw/mygit/100-exercises-to-learn-rust && cargo test --workspace 2>&1 | tail -30`
Expected: all workspace crates pass (the helper-crate accessor change is additive; axum only affects the outro crate). If an unrelated crate fails, note it and report rather than "fixing" it.

- [ ] **Step 3: Optional — smoke-test the running server**

The library exposes `run()`; to see it live, add a temporary `src/main.rs`… (skip in automated flow). The integration tests already exercise every endpoint end-to-end over the Router.

---

## Self-review

**1. Spec coverage:**
- POST /tickets (create) → Task 6 handler + Task 7 test 1-3 ✓
- GET /tickets/:id (retrieve) → Task 6 handler + Task 7 tests 4-5 ✓
- PATCH /tickets/:id (patch) → Task 6 handler + Task 7 tests 6-9 ✓
- 400 malformed JSON → AppError::Rejection (JsonRejection status) + test ✓
- 422 validation / bad status → AppError::Validation + tests ✓
- 404 missing ticket → AppError::TicketNotFound + tests ✓
- In-memory store behind RwLock → Task 3 + AppState ✓
- `{ "error": msg }` body on all errors → error.rs IntoResponse ✓
- JSON `TicketId` as plain number, status strings `ToDo|InProgress|Done` → data.rs + parse_status ✓

**2. Placeholder scan:** Every step carries complete code or an exact command with expected output; no TBDs.

**3. Type consistency:** `TicketResponse::from(Ticket)` (data.rs) used by all three handlers; `TicketId::from(u64)` + `into_inner()` (store.rs) used consistently; `CreateTicketRequest`/`PatchTicketRequest` match the JSON shapes in the tests; `AppError` variants used in lib.rs match error.rs definitions.
