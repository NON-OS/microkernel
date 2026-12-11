// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel modules under `src/services/lifecycle/` this crate reaches, each included by #[path].

#[path = "../../../../../../../src/services/lifecycle/trip_rows.rs"]
pub mod trip_rows;

#[path = "../../../../../../../src/services/lifecycle/trip_turn.rs"]
pub mod trip_turn;
