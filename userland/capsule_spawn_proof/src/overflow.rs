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

//! The child half of the guard-page check: a thread recurses without end on
//! the smallest stack std gives (1 MiB), which sits between guard pages. The
//! recursion faults at the guard below it and the kernel ends that thread;
//! the main thread, which never joins it, then checks a heap canary laid
//! down first.
//!
//! The main thread watches a depth counter instead of joining: std's join
//! expects the thread to have finished its closure, and one the kernel ended
//! never did.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// The thread recursed back out, which an endless recursion cannot.
pub const RETURNED: i32 = 11;
/// The thread ended and the canary is intact.
pub const INTACT: i32 = 12;
/// The canary was overwritten: the overflow ran into the heap.
pub const CORRUPTED: i32 = 13;
/// The thread stopped before it had used its stack: something other than
/// the guard ended it.
pub const SHALLOW: i32 = 14;

/// Frames entered so far.
static DEPTH: AtomicU64 = AtomicU64::new(0);
/// The highest and lowest frame addresses seen.
static HIGH: AtomicU64 = AtomicU64::new(0);
static LOW: AtomicU64 = AtomicU64::new(u64::MAX);

/// Stack used before the fault, at least: all of std's 1 MiB but the room
/// the thread's start takes above the first frame and one frame at the end.
const USED_ENOUGH: u64 = 1024 * 1024 - 64 * 1024;

// Endless on purpose: the guard page is what ends it.
#[allow(unconditional_recursion)]
#[inline(never)]
fn deeper(n: u64) -> u64 {
    DEPTH.fetch_add(1, Ordering::Relaxed);
    let frame = std::hint::black_box([n; 512]);
    let at = frame.as_ptr() as u64;
    HIGH.fetch_max(at, Ordering::Relaxed);
    LOW.fetch_min(at, Ordering::Relaxed);
    deeper(frame[n as usize % 512] + 1) + frame[0]
}

pub fn run() -> i32 {
    let canary: Vec<u64> = (0..4096u64).map(|i| i.wrapping_mul(0x9E37_79B9_7F4A_7C15)).collect();
    let Ok(handle) = std::thread::Builder::new().stack_size(64 * 1024).spawn(|| deeper(1)) else {
        return SHALLOW;
    };
    // Settled once the count has not moved for half a second; ten seconds
    // at most.
    let (mut last, mut still) = (0, 0);
    for _ in 0..200 {
        std::thread::sleep(Duration::from_millis(50));
        let d = DEPTH.load(Ordering::Relaxed);
        if d == last && d > 0 {
            still += 1;
            if still >= 10 {
                break;
            }
        } else {
            (last, still) = (d, 0);
        }
    }
    if handle.is_finished() {
        return RETURNED;
    }
    // Neither joined nor dropped: the thread is gone, and its handle with
    // its stack is left to the process's exit.
    std::mem::forget(handle);
    let used = HIGH.load(Ordering::Relaxed).saturating_sub(LOW.load(Ordering::Relaxed));
    if used < USED_ENOUGH {
        return SHALLOW;
    }
    let intact = canary.iter().enumerate().all(|(i, v)| *v == (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    if intact { INTACT } else { CORRUPTED }
}
