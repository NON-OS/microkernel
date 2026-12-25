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

//! What the terminal holds while hostile sequences stream in, counted by
//! the allocator: a sequence fed eight times longer must not make the
//! terminal hold more, and nothing a program sends may take it past a
//! ceiling set by its screen and scrollback.

#[path = "support/huge.rs"]
mod huge;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Mutex;

use huge::{huge, HUGE};
use nonos_vt::limits::{MAX_LINK, MAX_LINKS};
use nonos_vt::Term;

struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
/// The tests here read one shared count, so they take turns.
static TURN: Mutex<()> = Mutex::new(());

// SAFETY: every call is passed to System unchanged; only the counts are kept.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // SAFETY: as System::alloc, with the caller's layout.
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            let now = LIVE.fetch_add(l.size(), Relaxed) + l.size();
            PEAK.fetch_max(now, Relaxed);
        }
        p
    }

    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        // SAFETY: as System::dealloc, on what System gave.
        unsafe { System.dealloc(p, l) };
        LIVE.fetch_sub(l.size(), Relaxed);
    }
}

#[global_allocator]
static A: Counting = Counting;

/// The most the terminal held above `base` while `stream` was fed in
/// 64 KiB reads, and what it still held after.
fn held(t: &mut Term, stream: &[u8]) -> (usize, usize) {
    let base = LIVE.load(Relaxed);
    PEAK.store(base, Relaxed);
    for chunk in stream.chunks(64 * 1024) {
        t.feed(chunk);
        let _ = t.take_replies();
        let _ = t.take_dirty();
    }
    (PEAK.load(Relaxed) - base, LIVE.load(Relaxed).saturating_sub(base))
}

/// An 80x24 terminal with 200 lines of scrollback, scrolled full of
/// blank-styled text first, so what is measured is growth past a full one.
fn full_term() -> Term {
    let mut t = Term::new(80, 24, 200);
    for _ in 0..300 {
        t.feed(b"\x1b[1;31mfull line of text\x1b[m\r\n");
    }
    t
}

/// The longer of the two streams fed: half a megabyte, eight times the
/// shorter and 128 times the longest string the terminal keeps.
const LONG: usize = 512 << 10;

#[test]
fn a_longer_sequence_never_makes_the_terminal_hold_more() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    for &(name, head, body, tail) in HUGE {
        let short = huge(head, body, tail, LONG / 8);
        let long = huge(head, body, tail, LONG);
        let mut t = full_term();
        let (short_peak, _) = held(&mut t, &short);
        let mut t = full_term();
        let (long_peak, long_after) = held(&mut t, &long);
        println!("{name}: peak {short_peak} B over 64 KiB, {long_peak} B over 512 KiB, {long_after} B kept");
        assert!(
            long_peak <= short_peak + 4096,
            "{name}: {long_peak} B at 512 KiB against {short_peak} B at 64 KiB"
        );
        assert!(long_peak <= 2 << 20, "{name}: {long_peak} B held");
    }
}

#[test]
fn hyperlinks_are_held_to_their_ceiling() {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    // Each target as long as one may be: "https://", eight digits, a dot.
    let target = "x".repeat(MAX_LINK - 17);
    let mut stream = Vec::new();
    for i in 0..4 * MAX_LINKS {
        stream.extend_from_slice(
            format!("\x1b]8;;https://{i:08}.{target}\x07a\x1b]8;;\x07").as_bytes(),
        );
    }
    let mut t = full_term();
    let (peak, _) = held(&mut t, &stream);
    println!("links: peak {peak} B for {} distinct targets", 4 * MAX_LINKS);
    assert!(peak >= MAX_LINKS * MAX_LINK, "{peak} B: the targets were not kept");
    assert!(peak <= MAX_LINKS * (MAX_LINK + 64) + (1 << 20), "{peak} B held");
}
