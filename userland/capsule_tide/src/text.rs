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
//! The capsule names and lines, apart from the calls that use them so
//! the proofs can hold them on a host: volume names, sleeping caches'
//! names, the stats line, and the size of the heap.

use alloc::vec::Vec;

const HEX: &[u8; 16] = b"0123456789abcdef";

/// The volume name of a model file: a slash, then its name.
pub fn volume_name(file: &str) -> Vec<u8> {
    let mut n = Vec::with_capacity(file.len() + 1);
    n.push(b'/');
    n.extend_from_slice(file.as_bytes());
    n
}

/// The volume name of session `key` sleeping cache.
pub fn sleep_name(key: u64) -> Vec<u8> {
    let mut n = b"/tide-sleep-".to_vec();
    n.extend((0..16).rev().map(|i| HEX[(key >> (4 * i)) as usize & 15]));
    n
}

/// The volume name of the fitted model whose digest is `sha256`.
pub fn fitted_name(sha256: &[u8; 32]) -> Vec<u8> {
    let mut n = b"/tide-fitted-".to_vec();
    sha256.iter().for_each(|b| n.extend([HEX[(b >> 4) as usize], HEX[(b & 15) as usize]]));
    n
}

/// `[TIDE] nevl <kind> <source> <body>`, each in hex, and a newline.
pub fn stats_line(kind: u16, source: u16, body: &[u8]) -> Vec<u8> {
    let mut l = Vec::with_capacity(24 + 2 * body.len());
    l.extend_from_slice(b"[TIDE] nevl ");
    let hex = |l: &mut Vec<u8>, bytes: &[u8]| {
        bytes.iter().for_each(|b| l.extend([HEX[(b >> 4) as usize], HEX[(b & 15) as usize]]))
    };
    hex(&mut l, &kind.to_be_bytes());
    l.push(b' ');
    hex(&mut l, &source.to_be_bytes());
    l.push(b' ');
    hex(&mut l, body);
    l.push(b'\n');
    l
}

/// `[TIDE] workers <n>`: the threads computing beside the engine.
pub fn workers_line(n: u32) -> Vec<u8> {
    alloc::format!("[TIDE] workers {n}\n").into_bytes()
}

pub const HEAP_MIN: usize = 64 << 20;
pub const HEAP_MAX: usize = 4 << 30;

/// The heaps to try below a class `heap` bytes the kernel would not map:
/// seven eighths, three quarters, five eighths and half, each a whole MiB.
pub fn steps_down(heap: u64) -> [u64; 4] {
    [7, 6, 5, 4].map(|e| (heap / 8 * e) >> 20 << 20)
}

/// The heaps to try, largest first, for `free` bytes free: a quarter of it
/// between 64 MiB and 4 GiB, then half that, then the least. The engine
/// is one service among many on the machine; a model larger than its
/// share rides the tide, which needs a layer or two at a time.
pub fn heap_sizes(free: usize) -> [usize; 3] {
    let want = (free / 4).clamp(HEAP_MIN, HEAP_MAX);
    [want, (want / 2).max(HEAP_MIN), HEAP_MIN]
}
