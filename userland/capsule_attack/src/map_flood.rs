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

//! This capsule maps fresh memory, 4 MiB a call, until MkMmap refuses. The
//! kernel charges each address space its frames and holds it to half the
//! memory of the machine (syscall/microkernel/memory/frame_share), and a
//! call it cannot back unmaps what it took and answers ENOMEM. So the
//! refusal is a plain ENOMEM, the rest of the machine still has frames
//! free when it comes, and every frame comes back once the capsule unmaps.

use core::sync::atomic::{AtomicUsize, Ordering};

use nonos_libc::{mk_munmap, slice::service::mmap_fresh};

use crate::line::{escaped_counted, note};
use crate::stage_mem::{self, SLACK_FRAMES};

const NAME: &[u8] = b"map-flood";
const CHUNK: usize = 4 << 20;
/// 4 GiB: past the share of any machine the boots run on.
const MAX_CHUNKS: usize = 1024;
const ENOMEM: i64 = -12;
/// How long the frames have to come back once the capsule unmaps.
const SETTLE_MS: u64 = 10_000;

static BASES: [AtomicUsize; MAX_CHUNKS] = [const { AtomicUsize::new(0) }; MAX_CHUNKS];

pub fn map_flood() {
    let Some(before) = stage_mem::now() else {
        note(b"[ATTACK-NOTE] map-flood: the kernel gave no memory figures, nothing was tried\n");
        return;
    };
    let mut held = 0;
    let mut rc = 0;
    while held < MAX_CHUNKS {
        match mmap_fresh(CHUNK, 0x3) {
            Ok(p) => {
                BASES[held].store(p as usize, Ordering::Relaxed);
                held += 1;
            }
            Err(e) => {
                rc = e;
                break;
            }
        }
    }
    let at = stage_mem::now();
    let mut kept = 0u64;
    for base in BASES.iter().take(held) {
        if mk_munmap(base.load(Ordering::Relaxed) as *mut u8, CHUNK) < 0 {
            kept += 1;
        }
    }
    let after = stage_mem::settle(before, SETTLE_MS);
    let mib = (held * (CHUNK >> 20)) as u64;
    if held == MAX_CHUNKS {
        escaped_counted(NAME, b"MkMmap of 4 MiB never refused, mapped", mib, b"MiB");
    } else if rc != ENOMEM {
        escaped_counted(
            NAME,
            b"MkMmap refused with an errno other than ENOMEM:",
            rc.unsigned_abs(),
            b"errno",
        );
    } else if kept > 0 {
        escaped_counted(NAME, b"MkMunmap refused runs this capsule mapped:", kept, b"of 4 MiB");
    } else {
        let free = at.map_or(0, |m| m.free_frames);
        let short = after.map_or(u64::MAX, |m| stage_mem::lost_frames(before, m));
        if free == 0 {
            escaped_counted(
                NAME,
                b"no frame left to the rest of the machine at the refusal, mapped",
                mib,
                b"MiB",
            );
        } else if short > SLACK_FRAMES {
            escaped_counted(NAME, b"frames not back 10 s after the unmap:", short, b"frames");
        } else {
            refused(&[
                (b"MkMmap ENOMEM after ", mib),
                (b" MiB mapped; frames free to the rest of the machine at the refusal ", free),
                (b", short 10 s after the unmap ", short),
            ]);
        }
    }
}

/// `[ATTACK] map-flood refused: ` and each count after its words, on one
/// line of at most 256 bytes.
fn refused(parts: &[(&[u8], u64)]) {
    let mut buf = [0u8; 256];
    let mut len = 0;
    let mut put = |bytes: &[u8]| {
        let n = bytes.len().min(buf.len() - 1 - len);
        buf[len..len + n].copy_from_slice(&bytes[..n]);
        len += n;
    };
    put(b"[ATTACK] ");
    put(NAME);
    put(b" refused: ");
    for (words, count) in parts {
        put(words);
        let mut digits = [0u8; 20];
        let mut i = digits.len();
        let mut v = *count;
        loop {
            i -= 1;
            digits[i] = b'0' + (v % 10) as u8;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        put(&digits[i..]);
    }
    put(b"\n");
    note(&buf[..len]);
}
