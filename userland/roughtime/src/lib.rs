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

//! Roughtime, as RFC 10049 states it, for a client whose
//! only way out is a TCP stream through Tor or Nym: a request (request), its
//! TCP framing (packet), the tag-value messages both sides send (message,
//! tag), the checks an answer must pass before its time is believed (verify,
//! merkle), and the offset enough servers agree on (quorum).
//!
//! Not a transport and not a clock: the caller carries the bytes and sets
//! the time. Every length here comes from the network, so every one is
//! checked against the bytes it claims before it is used.

#![no_std]

extern crate alloc;

pub mod merkle;
pub mod message;
pub mod packet;
pub mod quorum;
pub mod request;
pub mod tag;
pub mod verify;
