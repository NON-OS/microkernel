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

//! RFC 1929 username and password, as the SOCKS front reads it: not a secret
//! but the caller's tag for its stream (circuit/isolation.rs), as Tor's
//! IsolateSOCKSAuth reads it. Any pair is accepted.

extern crate alloc;

use alloc::vec::Vec;

use super::auth_wire::{user_pass, AUTH_OK};
use super::conv::Conv;
use super::stage::{Stage, Step};

impl Conv {
    /// The username and password: kept as the stream's tag, and accepted.
    pub(super) fn auth(&mut self, out: &mut Vec<u8>) -> Step {
        match user_pass(&self.unsent) {
            None => Step::Wait,
            Some(Err(())) => Step::Over,
            Some(Ok((tag, used))) => {
                self.unsent.drain(..used);
                self.tag = tag;
                out.extend_from_slice(&AUTH_OK);
                self.stage = Stage::Request;
                Step::Next
            }
        }
    }
}
