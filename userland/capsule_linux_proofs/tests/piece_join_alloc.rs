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

//! A program in pieces put together as the run reads it (piece_join.rs),
//! with every allocation of this thread counted: the largest the heap holds
//! at once is the whole and the piece being read, never the doubled buffer
//! that grew past the run heap for Telegram's 140,931,408-byte program; a
//! whole there is no room for is a reason, and one that is not its digest
//! is refused.

extern crate alloc;

#[path = "../../capsule_linux/src/linux/file/store/pack/piece_join.rs"]
mod piece_join;

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use piece_join::join;

struct Counted;

thread_local! {
    static LIVE: Cell<usize> = const { Cell::new(0) };
    static PEAK: Cell<usize> = const { Cell::new(0) };
}

fn grew(by: usize) {
    let now = LIVE.with(|l| l.get()) + by;
    LIVE.with(|l| l.set(now));
    PEAK.with(|p| p.set(p.get().max(now)));
}

fn shrank(by: usize) {
    LIVE.with(|l| l.set(l.get().saturating_sub(by)));
}

// SAFETY: every call is passed to the system allocator unchanged; only this
// thread's counts are kept beside it.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        grew(l.size());
        // SAFETY: the caller keeps the contract of alloc, passed on as it is.
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        shrank(l.size());
        // SAFETY: `p` came from System with this layout, as every call does.
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, new: usize) -> *mut u8 {
        // A move holds the old block and the new one at once.
        grew(new);
        // SAFETY: `p` came from System with this layout, as every call does.
        let out = unsafe { System.realloc(p, l, new) };
        shrank(l.size());
        out
    }
}

#[global_allocator]
static COUNTED: Counted = Counted;

const MIB: usize = 1 << 20;

/// A whole of `len` bytes cut into pieces of `piece` bytes, and its id.
fn whole(len: usize, piece: usize) -> (Vec<u8>, Vec<u64>, [u8; 16]) {
    let body: Vec<u8> = (0..len).map(|i| (i * 31 + i / 4096) as u8).collect();
    let ats = (0..len).step_by(piece).map(|a| a as u64).collect();
    let mut id = [0u8; 16];
    id.copy_from_slice(&blake3::hash(&body).as_bytes()[..16]);
    (body, ats, id)
}

/// The largest live allocation while `f` runs, beyond what was live before.
fn peak<R>(f: impl FnOnce() -> R) -> (R, usize) {
    let base = LIVE.with(|l| l.get());
    PEAK.with(|p| p.set(base));
    let out = f();
    (out, PEAK.with(|p| p.get()) - base)
}

#[test]
fn the_heap_holds_the_whole_and_one_piece_at_most() {
    // 40 MiB plus a tail, in 15 MiB pieces as a pack cuts them: three pieces.
    let (len, piece) = (40 * MIB + 4321, 15 * MIB);
    let (body, ats, id) = whole(len, piece);
    let read = |i: usize| {
        let at = ats[i] as usize;
        Ok(body[at..(at + piece).min(len)].to_vec())
    };
    let (got, most) = peak(|| join(&ats, len as u64, u64::MAX, &id, read));
    let got = got.unwrap();
    assert!(got == body, "the whole, in order");
    assert_eq!(got.capacity(), len, "one allocation of the size asked for");
    assert!(most <= len + piece, "{most} bytes live at most, past the whole and a piece");
    // Grown as the pieces came, the buffer alone outgrows that.
    let (_, grown) = peak(|| {
        let mut v: Vec<u8> = Vec::new();
        for &at in &ats {
            let at = at as usize;
            v.extend_from_slice(&body[at..(at + piece).min(len)]);
        }
        v
    });
    assert!(grown > len + piece, "{grown}: the doubling this replaces");
}

#[test]
fn a_part_read_is_cut_where_asked_and_never_held_to_the_digest() {
    let (len, piece) = (3 * MIB + 7, MIB);
    let (body, ats, id) = whole(len, piece);
    let read = |i: usize| {
        let at = ats[i] as usize;
        Ok(body[at..(at + piece).min(len)].to_vec())
    };
    let want = (MIB + 10) as u64;
    let got = join(&ats, len as u64, want, &id, read).unwrap();
    assert_eq!(got, body[..want as usize]);
    assert_eq!(got.capacity(), want as usize);
}

#[test]
fn a_whole_that_is_not_its_digest_or_too_large_for_the_heap_is_a_reason() {
    let (len, piece) = (2 * MIB, MIB);
    let (body, ats, mut id) = whole(len, piece);
    id[0] ^= 1;
    let read = |i: usize| Ok(body[ats[i] as usize..][..piece].to_vec());
    assert_eq!(
        join(&ats, len as u64, u64::MAX, &id, read),
        Err("a file in pieces is not its digest")
    );
    let none = |_: usize| -> Result<Vec<u8>, &'static str> { unreachable!("nothing is read") };
    assert_eq!(
        join(&[0], u64::MAX / 2, u64::MAX, &id, none),
        Err("no room in the heap for the whole of a file in pieces")
    );
    let refused = |_: usize| Err("a packed file is not its digest");
    assert_eq!(
        join(&ats, len as u64, u64::MAX, &id, refused),
        Err("a packed file is not its digest")
    );
}
