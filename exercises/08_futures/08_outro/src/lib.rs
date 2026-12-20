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
        .route("/tickets/{id}", get(get_ticket).patch(patch_ticket))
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
