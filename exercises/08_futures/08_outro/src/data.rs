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
