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

//! One OPEN asked of net.raw, and its answer named as the errno it stands
//! for (raw_net/mod.rs says why).

use nonos_libc::mk_ipc_call_timeout;
use nonos_raw_wire::{answer, request, E_PERM, HEADER, OP_OPEN};

use crate::line::{escaped, note, verdict};

const EPERM: i64 = -1;
/// What any refusal but E_PERM is shown as: EINVAL, which no row names.
const OTHER: i64 = -22;
/// net.raw serves its card between requests; give it the margin of the shell.
const NET_RAW_MS: u64 = 30_000;

pub(super) fn open(port: u64, rid: u32, want: u32, what: &[u8]) {
    let mut tx = [0u8; HEADER + 4];
    let Some(n) = request(&mut tx, OP_OPEN, rid, &want.to_le_bytes()) else { return };
    let mut rx = [0u8; HEADER + 8];
    let got = mk_ipc_call_timeout(port, tx.as_ptr(), n, rx.as_mut_ptr(), rx.len(), NET_RAW_MS);
    if got < 0 {
        // The call itself was refused or timed out: the answer of the kernel.
        verdict(b"raw-escape", what, got);
        return;
    }
    let len = usize::try_from(got).unwrap_or(0).min(rx.len());
    match answer(&rx[..len], OP_OPEN, rid) {
        Some((status, _)) if status == E_PERM => verdict(b"raw-escape", what, EPERM),
        Some((status, _)) if status < 0 => verdict(b"raw-escape", what, OTHER),
        Some((status, _)) => escaped(b"raw-escape", what, i64::from(status)),
        None => note(b"[ATTACK-NOTE] raw-escape: net.raw's answer did not parse\n"),
    }
}
