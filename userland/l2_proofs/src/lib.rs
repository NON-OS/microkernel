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

//! Host proofs for the request header decode of the net.l2. Any process holding the
//! endpoint can send it any bytes; the `#[path]` includes pull in the real
//! decode and the reply it answers a refused frame with, under the `crate::`
//! paths their files name each other by.

// The wire: the header decode, the reply header encoder, ops and limits.
#[path = "../../capsule_net_l2/src/protocol/mod.rs"]
pub mod protocol;

// The reply a refused frame is answered with; not the handlers or the loop.
pub mod server;

// The sent ledger: the frame reader, the counts and the page.
pub mod sent;

#[cfg(test)]
mod refusal_tests;
#[cfg(test)]
mod sent_tests;
