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

//! Any bytes as a vfs reply to the SDK's file client, through the checks of
//! `sdk/nonos_std/src/fs/reply.rs` as they ship: a reply is taken exactly
//! when it holds vfs's magic, version and the op asked and a zero status,
//! its body the bytes after; a word is read only from a body holding four
//! bytes, and a write count only when it is no more than was sent.

#![no_main]

use libfuzzer_sys::fuzz_target;
use net_proofs::sdk_fs_reply::fs::{body, word, wrote, OPS};

fuzz_target!(|data: &[u8]| {
    let Some((&[pick, sent], rx)) = data.split_first_chunk::<2>() else { return };
    let op = OPS[usize::from(pick % 8)];
    let mut rx = rx.to_vec();
    // Under bit 3 the reply is vfs's for this op, so the status is reached.
    if pick & 8 != 0 && rx.len() >= 8 {
        rx[..8].copy_from_slice(&[0x46, 0x56, 0x4F, 0x4E, 1, 0, op as u8, (op >> 8) as u8]);
    }
    let ours = rx.len() >= 8 && rx[..4] == [0x46, 0x56, 0x4F, 0x4E] && rx[4..6] == [1, 0];
    let want = match rx.len() {
        n if n < 24 => Err(1),
        _ if !ours || rx[6..8] != op.to_le_bytes() => Err(2),
        _ if rx[20..24] != [0; 4] => Err(3),
        _ => Ok(&rx[24..]),
    };
    let got = body(&rx, op);
    assert_eq!(got, want, "a reply of {} bytes to op {op}", rx.len());
    let Ok(b) = got else { return };
    let first = (b.len() >= 4).then(|| u32::from_le_bytes(b[..4].try_into().unwrap()));
    assert_eq!(word(b), first, "the first word");
    let sent = usize::from(sent);
    assert_eq!(wrote(b, sent), first.map(|n| n as usize).filter(|&n| n <= sent), "the count");
});
