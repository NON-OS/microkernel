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
//! A delta is held to the size it states while it is applied, not only once
//! it is done: a short delta of repeated copies must not grow the output past
//! that size, and this binary counts the heap it takes to show it.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use nonos_git::{apply_delta, PackError};

struct Counting;

static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call goes to the system allocator with the layout it came
// with; the counters only add and take away sizes, and touch no block.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let now = HELD.fetch_add(layout.size(), Ordering::SeqCst) + layout.size();
        PEAK.fetch_max(now, Ordering::SeqCst);
        System.alloc(layout)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        HELD.fetch_sub(layout.size(), Ordering::SeqCst);
        System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// A size as the delta header writes it: seven bits a byte, low first.
fn size(mut n: usize, out: &mut Vec<u8>) {
    loop {
        let b = (n & 0x7F) as u8;
        n >>= 7;
        if n == 0 {
            out.push(b);
            return;
        }
        out.push(b | 0x80);
    }
}

const BASE: usize = 0x1_0000;

fn delta(target: usize, body: &[u8]) -> Vec<u8> {
    let mut d = Vec::new();
    size(BASE, &mut d);
    size(target, &mut d);
    d.extend_from_slice(body);
    d
}

#[test]
fn repeated_copies_past_the_target_are_refused_before_they_are_held() {
    let base = vec![0u8; BASE];
    // 0x80 alone: copy 64 KiB from offset 0. A thousand of them ask for
    // 64 MiB against a stated target of 64 KiB.
    let d = delta(BASE, &[0x80; 1024]);
    let before = HELD.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    assert_eq!(apply_delta(&base, &d).err(), Some(PackError::BadDelta));
    let grew = PEAK.load(Ordering::SeqCst) - before;
    assert!(grew <= 4 * BASE, "applying took {grew} bytes for a 64 KiB target");
}

#[test]
fn a_literal_past_the_target_is_refused() {
    let base = vec![0u8; BASE];
    let mut body = vec![0x80];
    body.push(0x02);
    body.extend_from_slice(b"ab");
    assert_eq!(apply_delta(&base, &delta(BASE + 1, &body)).err(), Some(PackError::BadDelta));
}

#[test]
fn a_delta_that_meets_its_target_exactly_still_applies() {
    let base: Vec<u8> = (0..BASE).map(|i| i as u8).collect();
    let mut body = vec![0x80];
    body.push(0x03);
    body.extend_from_slice(b"xyz");
    let out = apply_delta(&base, &delta(BASE + 3, &body)).unwrap();
    assert_eq!(&out[..BASE], &base[..]);
    assert_eq!(&out[BASE..], b"xyz");
}
