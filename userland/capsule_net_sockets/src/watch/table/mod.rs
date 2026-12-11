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

//! Who waits on which socket, and what each has yet to be told.
//!
//! The service is the only writer, and every operation is a plain function
//! of the table and its arguments, so sockets_proofs drives it with any
//! sequence a client and the transports could produce.
//!
//! Both hops of the push mount this module (net.core keyed by its own
//! handles, net.sockets by socket); what only one of them uses lives in a
//! file beside it that only that one mounts (rearm.rs and waiter_gone.rs
//! for net.sockets, sweep.rs for net.core), so neither compiles code it
//! never calls.
//!
//! The rules, one per field:
//! - `armed`: the directions a rise in readiness must be reported for.
//!   WATCH arms the directions not already ready (its reply told the client
//!   the current level); an op answering E_AGAIN in a direction re-arms it.
//! - `pending`: bits fired and not yet handed to the client.
//! - `inflight`: bits sent in the doorbell outstanding, kept until its ARM
//!   says it arrived. A doorbell that lands while its thread waits on a
//!   the reply of the call is dropped by the kernel with every other uncorrelated
//!   message, so delivery is never taken on trust: an ARM naming any other
//!   seq (the client lost the doorbell and does not know it) hands those
//!   bits back, and nothing fired is ever lost.
//! - `hup_told`: HUP and ERR are reported unasked, each once.
//! - A waiter has at most one doorbell outstanding; the next goes only after
//!   its ARM, so the inbox of a waiter holds at most one doorbell from here.

mod fire;
mod slots;
mod types;

pub use types::*;
