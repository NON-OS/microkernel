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

//! `dbg_drain_to_serial`: from the panic path, writes every debug ring
//! entry still held as one fatal serial line with tag, TSC, cpu, pid and
//! hex payload, between begin and end markers.

use core::sync::atomic::Ordering;

use crate::sys::serial::Line;

use super::storage::ring;
use super::types::{DbgEntry, MAGIC, RING_LEN, RING_MASK};

pub fn dbg_drain_to_serial() {
    let ring = ring();
    if ring.magic.load(Ordering::Relaxed) != MAGIC {
        return;
    }
    let head = ring.head.load(Ordering::Acquire);
    let count = head.min(RING_LEN as u32);
    let start = head - count;
    // From the panic path: each line whole, through the fatal writer.
    Line::new().str(b"[DBG-RING] drain begin head=").hex(head as u64).end_fatal();
    for i in start..head {
        emit_one(&ring.entries[(i & RING_MASK) as usize]);
    }
    Line::new().str(b"[DBG-RING] drain end").end_fatal();
}

fn emit_one(entry: &DbgEntry) {
    const HEX: &[u8] = b"0123456789ABCDEF";
    let mut l = Line::new();
    let word = |a: &core::sync::atomic::AtomicU32| a.load(Ordering::Relaxed) as u64;
    l.str(b"DBG ").hex(word(&entry.tag)).str(b" ts=").hex(word(&entry.ts));
    l.str(b" cpu=").hex(word(&entry.cpu)).str(b" pid=").hex(word(&entry.pid)).str(b" pl=");
    for b in entry.payload.iter().map(|b| b.load(Ordering::Relaxed)) {
        l.str(&[HEX[(b >> 4) as usize], HEX[(b & 0x0F) as usize]]);
    }
    l.end_fatal();
}
