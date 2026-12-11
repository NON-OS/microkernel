// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/smp/` this crate reaches, each included by #[path].

#[path = "../../../../../../src/smp/ticket.rs"]
pub mod ticket;

#[path = "../../../../../../src/smp/ticket_guard.rs"]
pub mod ticket_guard;

pub use ticket::{TicketGuard, TicketMutex};
