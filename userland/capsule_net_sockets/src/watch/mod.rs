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

//! Readiness pushed to a waiting thread: the watch table and the doorbell
//! wire format, each a plain function of its inputs, so sockets_proofs
//! drives them through any sequence a client and the transports produce.

pub mod body;
pub mod doorbell;
pub mod doorbell_read;
pub mod fan;
pub mod rearm;
mod serve;
pub mod table;
pub mod waiter_gone;

pub use serve::{arm, from_core, owed, rearm_after, settle, tell, unwatch, watch};
