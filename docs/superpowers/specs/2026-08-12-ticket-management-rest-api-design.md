# Ticket Management REST API — Design

**Exercise:** `exercises/08_futures/08_outro`
**Date:** 2026-08-12
**Status:** Approved (axum + in-memory store + automated tests)

## Goal

Build an asynchronous REST API that exposes the ticket management system built
throughout the course (chapters 06 and 07). The API must support three
operations:

- Create a ticket
- Retrieve ticket details
- Patch a ticket

Dependencies are sourced from crates.io as needed.

## Domain model (reused from the course)

| Type | Source |
|---|---|
| `TicketTitle`, `TicketDescription` | `helpers/ticket_fields` (validated newtypes) |
| `Ticket`, `TicketDraft`, `TicketPatch`, `Status` | written locally, mirrors `07_threads/10_patch` |
| `TicketStore`, `TicketId` | written locally, mirrors `07_threads/10_patch` |

- `Ticket { id: TicketId(u64), title, description, status }`
- `TicketDraft { title, description }` → `TicketStore::add_ticket`
- `TicketPatch { id, title: Option, description: Option, status: Option }`
- `Status { ToDo, InProgress, Done }`
- Validation rules: title non-empty ≤ 50 bytes; description non-empty ≤ 500 bytes.

## Technology choices

- **HTTP framework:** `axum` (tokio-native, latest stable — likely 0.8.x).
- **Serialization:** `serde` + `serde_json`.
- **Store:** in-memory `TicketStore` behind `tokio::sync::RwLock`, shared via
  `Arc` and the axum `State` extractor.
- **Test helpers:** `tower` (`ServiceExt::oneshot`) + `http-body-util`, dev-dependencies.

## Architecture

```
src/
  lib.rs      — Router assembly, AppState, `app()` (testable) + `run()` (serve)
  data.rs     — Ticket, TicketDraft, TicketPatch, Status (serde impls)
  store.rs    — TicketStore, TicketId (serde impls)
  error.rs    — AppError → IntoResponse
tests/
  api.rs      — end-to-end tests against the Router via oneshot
```

`TicketId` serializes as a plain JSON number; the URL path `:id` is parsed into
a `TicketId` (inner field crate-visible for construction).

Concurrency: reads take the store's read lock, writes take the write lock —
the API stays fully async throughout.

## Endpoints

| Method & path | Body | Success | Errors |
|---|---|---|---|
| `POST /tickets` | `{title, description}` | `201` + created ticket | `400` malformed JSON, `422` invalid title/description |
| `GET /tickets/:id` | — | `200` + ticket | `404` |
| `PATCH /tickets/:id` | `{title?, description?, status?}` | `200` + updated ticket | `400`, `422` bad status/validation, `404` |

- `status` strings: `"ToDo"`, `"InProgress"`, `"Done"`.
- Success responses return the full ticket JSON: `{"id": 0, "title": "...", "description": "...", "status": "ToDo"}`.

## Error handling

Single `AppError` enum mapped to responses:

| Variant | Status |
|---|---|
| JSON rejection (malformed body) | 400 |
| Invalid title/description / bad status string | 422 |
| Ticket not found | 404 |

All errors return `{ "error": "<message>" }` as the JSON body.

## Testing

`tests/api.rs` — end-to-end against the Router (no network bind):

1. `POST /tickets` → 201, id increments, fields echoed back.
2. `POST /tickets` with empty title → 422.
3. `GET /tickets/:id` existing → 200 with correct data.
4. `GET /tickets/:id` missing → 404.
5. `PATCH /tickets/:id` title → 200 with updated title.
6. `PATCH /tickets/:id` status → 200 with new status.
7. `PATCH /tickets/:id` missing id → 404.
8. `PATCH /tickets/:id` invalid status string → 422.
9. `POST /tickets` malformed JSON → 400.

## Out of scope

- Persistence to disk / restarts.
- Authentication, CORS, logging middleware.
- Listing/search endpoints, deletion.