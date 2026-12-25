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

//! Any output into the terminal, cut into reads anywhere, some of it
//! repeated to make sequences huge, with the host resizing, scrolling,
//! copying and searching between reads. It never panics; after every step
//! the cursor is on screen, every row is as wide as the screen and the
//! reply queue is under its ceiling; what the terminal holds stays under a
//! ceiling set by its screen and scrollback; the output draws the same fed
//! whole or a byte at a time; and after CAN and RIS the screen is the one a
//! fresh terminal shows.

#![no_main]

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use libfuzzer_sys::fuzz_target;
use nonos_vt::Term;

#[path = "../../tests/support/check.rs"]
mod check;
#[path = "../../tests/support/rng.rs"]
mod rng;

use check::{check, poke};
use rng::Rng;

struct Counting;

static LIVE: AtomicUsize = AtomicUsize::new(0);

// SAFETY: every call is passed to System unchanged; only the counts are kept.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        // SAFETY: as System::alloc, with the caller's layout.
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            LIVE.fetch_add(l.size(), Relaxed);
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

/// What one terminal of at most 200x80 with 200 lines of scrollback may
/// hold: its screens and scrollback, the marks on their lines, its
/// hyperlink targets and the run's own record of what it fed.
const CEILING: usize = 24 << 20;

/// The output fed in one run is kept to this, so a run stays quick: still
/// eight times the longest string sequence the terminal keeps.
const MAX_FED: usize = 32 << 10;

fn state(t: &mut Term) -> (Vec<String>, (usize, usize), String, Vec<u8>) {
    let c = t.cursor();
    (t.screen_text(), (c.x, c.y), t.title().to_string(), t.take_replies())
}

fuzz_target!(|data: &[u8]| {
    let base = LIVE.load(Relaxed);
    let mut t = Term::new(80, 24, 200);
    let mut fed = Vec::new();
    let (mut i, mut round) = (0usize, 0usize);
    while i < data.len() {
        let op = data[i];
        i += 1;
        let n = usize::from(op >> 3) + 1;
        let arg = &data[i..(i + n).min(data.len())];
        match op & 7 {
            0..=3 => {
                t.feed(arg);
                fed.extend_from_slice(arg);
                i += arg.len();
            }
            4 => {
                // The read after the count, repeated: a sequence grown huge.
                let times = usize::from(arg.first().copied().unwrap_or(1)) * 64;
                let body = &data[(i + 1).min(data.len())..(i + 1 + n).min(data.len())];
                for _ in 0..times {
                    if fed.len() + body.len() > MAX_FED {
                        break;
                    }
                    t.feed(body);
                    fed.extend_from_slice(body);
                }
                i += 1 + body.len();
            }
            _ => {
                let mut r =
                    Rng::new(u64::from(op) << 8 | u64::from(arg.first().copied().unwrap_or(0)));
                poke(&mut t, &mut r, round);
                i += arg.len().min(1);
            }
        }
        check(&mut t);
        let held = LIVE.load(Relaxed).saturating_sub(base);
        assert!(held <= CEILING, "the terminal holds {held} bytes");
        round += 1;
        if fed.len() >= MAX_FED {
            break;
        }
    }

    let mut whole = Term::new(80, 24, 200);
    whole.feed(&fed);
    let mut bytes = Term::new(80, 24, 200);
    for b in &fed {
        bytes.feed(core::slice::from_ref(b));
    }
    assert_eq!(state(&mut bytes), state(&mut whole), "a byte at a time draws differently");

    whole.feed(b"\x18\x1bcok");
    let mut fresh = Term::new(80, 24, 200);
    fresh.feed(b"ok");
    assert_eq!(state(&mut whole), state(&mut fresh), "CAN and RIS do not give a fresh screen");
});
