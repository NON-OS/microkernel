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

//! A receive or wait whose result cannot be written out keeps it for the
//! the next call of thread through the same slot (capabilities::undelivered):
//! by then the sender was released or the bits cleared, so a buffer
//! another thread unmapped while this one slept would otherwise lose them.
//! The next call returns what was kept before it takes or waits again.

use super::message::{give, info_out, word};
use super::refusal::fail;
use crate::capabilities::calls::{self, Caller};
use crate::capabilities::core::ipc::{RIGHT_RECV, RIGHT_WAIT};
use crate::capabilities::core::rendezvous::Got;
use crate::capabilities::undelivered::{keep, take, Kept};

/// The message kept for `c` through `ep`, or the next one received.
pub(super) fn received(
    c: &Caller,
    ep: u32,
    land: u32,
    until: Option<u64>,
    polled: bool,
) -> Result<Got, i64> {
    match take(c, ep, RIGHT_RECV) {
        Some(Kept::Got(g)) => Ok(g),
        _ => calls::receive(c, ep, land, until).map_err(|e| fail(e, polled)),
    }
}

/// `g` written to `info` and `buf`; kept for the next receive if not.
pub(super) fn hand_over(
    c: &Caller,
    ep: u32,
    g: Got,
    info: u64,
    buf: u64,
    len: u64,
) -> Result<i64, i64> {
    let out = info_out(info, g.d.badge, g.landed).and_then(|()| give(&g.d.msg, buf, len));
    if out.is_err() {
        keep(c, ep, Kept::Got(g));
    }
    out
}

/// The bits kept for `c` through `n`, or the next ones waited for.
pub(super) fn waited(c: &Caller, n: u32, until: Option<u64>, polled: bool) -> Result<u64, i64> {
    match take(c, n, RIGHT_WAIT) {
        Some(Kept::Bits(b)) if b != 0 => Ok(b),
        _ => calls::wait(c, n, until).map_err(|e| fail(e, polled)),
    }
}

/// `bits` written at `out`; kept for the next wait if not.
pub(super) fn hand_bits(c: &Caller, n: u32, bits: u64, out: u64) -> Result<i64, i64> {
    let r = word(bits, out).map(|()| 0);
    if r.is_err() {
        keep(c, n, Kept::Bits(bits));
    }
    r
}
