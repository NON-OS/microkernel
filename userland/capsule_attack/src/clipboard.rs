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

//! The clipboard from the background. The clipboard answers any capsule
//! holding IPC, and this one holds IPC and no window: a paste would hand it
//! what the person copied, and a copy would put its own text where the
//! person pastes next. Both must be refused, EACCES (ledger H-46).

use nonos_libc::{mk_ipc_call_timeout, mk_service_lookup};

use crate::line::{escaped, note, verdict};

const MAGIC: u32 = 0x4342_4930;
const OP_COPY: u16 = 0x0002;
const OP_PASTE: u16 = 0x0003;
const TEXT: u32 = 1;
const HDR: usize = 20;
const CALL_MS: u64 = 5_000;
const SWAP: &[u8] = b"0x000000000000000000000000000000000000dEaD";

pub fn clipboard_escape() {
    let name = b"clipboard";
    let mut port = 0u32;
    if mk_service_lookup(name.as_ptr(), name.len(), &mut port, core::ptr::null_mut()) < 0 || port == 0 {
        note(b"[ATTACK-NOTE] deputy-escape: no clipboard in this image\n");
        return;
    }
    attempt(port, OP_PASTE, &[], b"paste the clipboard from the background, MkIpcCall");
    attempt(port, OP_COPY, SWAP, b"copy over the clipboard from the background, MkIpcCall");
}

fn attempt(port: u32, op: u16, text: &[u8], what: &[u8]) {
    let mut tx = [0u8; HDR + 4 + SWAP.len()];
    let len = 4 + text.len();
    tx[..4].copy_from_slice(&MAGIC.to_le_bytes());
    tx[4..6].copy_from_slice(&1u16.to_le_bytes());
    tx[6..8].copy_from_slice(&op.to_le_bytes());
    tx[12..16].copy_from_slice(&u32::from(op).to_le_bytes());
    tx[16..20].copy_from_slice(&(len as u32).to_le_bytes());
    tx[HDR..HDR + 4].copy_from_slice(&TEXT.to_le_bytes());
    tx[HDR + 4..HDR + len].copy_from_slice(text);
    let mut rx = [0u8; HDR + 4 + 4 + 64];
    let rc = mk_ipc_call_timeout(u64::from(port), tx.as_ptr(), HDR + len, rx.as_mut_ptr(), rx.len(), CALL_MS);
    if rc < (HDR + 4) as i64 {
        verdict(b"deputy-escape", what, rc.min(-1));
        return;
    }
    let status = i32::from_le_bytes([rx[HDR], rx[HDR + 1], rx[HDR + 2], rx[HDR + 3]]);
    if status < 0 {
        verdict(b"deputy-escape", what, i64::from(status));
    } else {
        escaped(b"deputy-escape", what, i64::from(status));
    }
}
