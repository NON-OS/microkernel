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

//! The server's one call to a driver, as capsule_audio/src/sink/call.rs
//! makes it: no call to a driver that is quiet, and a driver that missed an
//! answer made quiet. The IPC is the sim's, whose clock a call that gets no
//! answer moves on by the call's timeout. The quiet table is the thread's,
//! so each test has its own.

use super::quiet::Quiet;
use crate::sim;

thread_local! {
    static QUIET: Quiet = const { Quiet::new() };
}

pub(super) fn call(port: u32, tx: &[u8], rx: &mut [u8]) -> Option<usize> {
    if !QUIET.with(|q| q.may_call(port, sim::now() as i64)) {
        return None;
    }
    let got = sim::ipc_call(port, tx, rx);
    if got == 0 {
        QUIET.with(|q| q.missed(port, sim::now() as i64));
        return None;
    }
    QUIET.with(|q| q.answered(port));
    Some(got)
}
