// NONOS Operating System (AGPL-3.0-or-later)

#[path = "../../../../../../src/smp/ticket.rs"]
pub mod ticket;

#[path = "../../../../../../src/smp/ticket_guard.rs"]
pub mod ticket_guard;

pub use ticket::{TicketGuard, TicketMutex};
