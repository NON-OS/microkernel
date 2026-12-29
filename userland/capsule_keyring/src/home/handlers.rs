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

//! The home operations on the keyring's wire (answer.rs answers them).

use alloc::vec::Vec;

use super::answer::answer;
use super::Homes;
use crate::protocol::{encode_response, Request};

/// The answer to a home op from the personality; `held` says whether a
/// passphrase is set at all.
pub fn handle(homes: &mut Homes, held: bool, req: Request<'_>) -> Vec<u8> {
    let now = nonos_libc::mk_uptime_ms();
    let (status, body) = answer(homes, held, req.op, req.payload, now, &mut crate::lock::fresh);
    let reply = encode_response(req.seq, status, &body);
    let mut body = body;
    nonos_lock::wipe::secure_zero(&mut body);
    reply
}
