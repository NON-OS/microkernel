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

//! One call to the driver, bounded, and none to a driver that has just
//! missed one (quiet.rs).

use nonos_libc::{ipc_call, mk_uptime_ms};

use super::quiet::Quiet;

const CALL_TIMEOUT_MS: u64 = 1000;

static QUIET: Quiet = Quiet::new();

/// The reply length, or none when the driver did not answer or is quiet.
pub(super) fn call(port: u32, tx: &[u8], rx: &mut [u8]) -> Option<usize> {
    if !QUIET.may_call(port, mk_uptime_ms()) {
        return None;
    }
    let got = ipc_call(port as u64, &tx, &mut rx[..], CALL_TIMEOUT_MS);
    if got <= 0 {
        QUIET.missed(port, mk_uptime_ms());
        return None;
    }
    QUIET.answered(port);
    Some(got as usize)
}
