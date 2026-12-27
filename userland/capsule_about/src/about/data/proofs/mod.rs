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

//! What this boot proved, read from the kernel and judged in one place.
//!
//! `read` takes one sample and has a worker ask the TPM; `check` settles the document it
//! signs; `judge` turns both into the board, and is the only place a state
//! is decided. This window holds AttestRead and nothing that touches the
//! network: the route comes from the attest service, where only the
//! transports may post.

pub mod census;
pub mod check;
pub mod evidence;
pub mod firmware;
pub mod judge;
pub mod live;
mod read;
pub mod words;

pub use read::{
    admissions, admitted_caps, answer, board, clock, live_inputs, sample, send, uptime_ms,
};
