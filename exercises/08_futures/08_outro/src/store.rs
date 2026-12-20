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
