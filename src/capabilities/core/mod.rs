// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The capability core of the target object model: one pure `step` over the
//! processes' capability tables, written to be extracted whole and refined
//! against `Formal.Cap`.

mod bounds;
pub mod create;
pub mod deadline;
mod derive;
pub mod ipc;
pub mod life;
pub mod links;
pub mod look;
pub mod make;
pub mod make_steps;
pub mod mask;
pub mod member;
pub mod msg_wire;
pub mod notice;
pub mod objects;
mod outcome;
pub mod quota;
mod relink;
pub mod rendezvous;
mod revoke;
pub mod room;
mod slot;
mod step;
pub mod sweep;
mod types;
pub mod waits;

pub use step::step;
pub use types::{
    Call, Cap, CapError, Handle, Pid, SlotRef, Table, KIND_ENDPOINT, KIND_NOTIFICATION, SLOTS,
};
