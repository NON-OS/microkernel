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

//! The City at the busiest view a person can bring it to, as the capsule
//! draws it (capsule_city city/looks.rs): the recorded city with 48 more
//! agents sent to its files, the neon view stood as far back as it goes, the
//! window 1080p and 4K. For each look, its caches given all they ask and its
//! kept towers all made: the frame drawn and graded, median and 90th
//! percentile, and the most heap it held. Then, for the neon looks, the
//! smallest heap on which each still draws itself, its caches given the
//! room the City gives them (capsule_city city/budget.rs: what is free less
//! a quarter of the heap); on every smaller heap each gives way to the
//! Blueprint and says so, and on none does a block it could not do without
//! end the program. With the argument `zoom`, the heap the neon look holds
//! at each step back, with no room for its caches. Run with --release on
//! one core (taskset -c N), for the numbers a one-core, 256 MiB desktop
//! gives the City.

extern crate alloc;

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, Ordering::Relaxed};
use std::time::Instant;

use city_neon::iso::FARTHEST;
use city_proofs::{replay, TERMINAL16};
use nonos_city::City;
use nonos_eventlog::{Edit, Event};
use nonos_toolkit::design::city_theme::CITY_THEMES;

// The City looks and the grade over them, as the City lays them out.
#[path = "../../capsule_city/src/city"]
mod city {
    pub mod grade;
    pub mod looks;
    mod looks_neon;
}

use city::looks::{Look, Looks};

/// Every block this program holds, the most it held, and a cap on it: a
/// block past the cap is refused, as a heap that cannot grow refuses one.
struct Counted;
static LIVE: AtomicIsize = AtomicIsize::new(0);
static PEAK: AtomicIsize = AtomicIsize::new(0);
static CAP: AtomicIsize = AtomicIsize::new(isize::MAX);

// SAFETY: every block is the system allocator's, passed on unchanged; the
// counts are plain atomics and change no block.
unsafe impl GlobalAlloc for Counted {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let by = l.size() as isize;
        if LIVE.load(Relaxed) + by > CAP.load(Relaxed) {
            return core::ptr::null_mut();
        }
        // SAFETY: the layout is the caller's, as alloc asks.
        let p = unsafe { System.alloc(l) };

        if !p.is_null() {
            let now = LIVE.fetch_add(by, Relaxed) + by;
            PEAK.fetch_max(now, Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        LIVE.fetch_sub(l.size() as isize, Relaxed);
        // SAFETY: the block and its layout are the caller's, from alloc.
        unsafe { System.dealloc(p, l) }
    }
}

#[global_allocator]
static A: Counted = Counted;

const MIB: f64 = (1 << 20) as f64;
/// Frames drawn first: a sprite is made for at most four finished towers a
/// frame, so the recorded city's are all kept after some 220.
const WARM: usize = 300;
const FRAMES: usize = 200;

/// The recorded city with agents 16 to 63 each editing a file.
fn busiest() -> City {
    let mut city = replay(TERMINAL16).expect("the recorded log reads");
    let (n, t) = (city.buildings.len(), city.t_ms);
    for k in 16..64u16 {
        let path = city.buildings[(k as usize * 13) % n].path.clone();
        let edit =
            Edit { task: 900 + k as u32, agent: k, added: 1, removed: 0, size: 9, path: &path };
        city.apply_event(t, &Event::Edit(edit));
    }
    city
}

/// Looks with the neon view stood as far back as it goes.
fn far() -> Looks {
    let mut looks = Looks::default();
    (0..FARTHEST).for_each(|_| looks.zoom(false));
    looks
}

/// `frames` frames of `look` drawn and graded at `w` by `h`: the time each
/// took in microseconds, and the last answer.
fn frames(
    looks: &mut Looks,
    city: &City,
    look: Look,
    (w, h): (u32, u32),
    px: &mut [u32],
    (from, n): (usize, usize),
    room: &dyn Fn() -> Option<usize>,
) -> (Vec<u64>, Result<(), &'static str>) {
    let theme = CITY_THEMES.iter().position(|t| t.persist > 0).unwrap_or(0);
    let (mut times, mut said) = (Vec::with_capacity(n), Ok(()));
    for f in from..from + n {
        let begun = Instant::now();
        looks.before(theme, true, room());
        let at = (city.t_ms + 60_000 + f as u64 * 16, f as u64 * 16);
        said = looks.draw(look, city, at, (px, w as usize), (w, h));
        looks.grade.apply(&CITY_THEMES[theme], (px, w as usize), (w, h), true);
        times.push(begun.elapsed().as_micros() as u64);
    }
    (times, said)
}

/// The smallest heap, in steps of a MiB, on which `look` draws itself at
/// `w` by `h`, its caches given what the City's budget gives them.
fn least(city: &City, look: Look, (w, h): (u32, u32)) -> Option<usize> {
    let mut px = vec![0u32; (w * h) as usize];
    (1..=160).find(|&mib| {
        let mut looks = far();
        let (base, size) = (LIVE.load(Relaxed), (mib << 20) as isize);
        CAP.store(base + size, Relaxed);
        let room = || {
            let used = LIVE.load(Relaxed) - base;
            Some((size - used - size / 4).max(0) as usize)
        };
        let (_, said) = frames(&mut looks, city, look, (w, h), &mut px, (0, 3), &room);
        CAP.store(isize::MAX, Relaxed);
        said.is_ok()
    })
}

/// The heap the neon look holds after three frames at each step back, at
/// 1080p, with no room for its caches.
fn by_zoom(city: &City) {
    let (w, h) = (1920u32, 1080u32);
    let mut px = vec![0u32; (w * h) as usize];
    for out in 0..=FARTHEST {
        let mut looks = Looks::default();
        (0..out).for_each(|_| looks.zoom(false));
        let base = LIVE.load(Relaxed);
        PEAK.store(base, Relaxed);
        let _ = frames(&mut looks, city, Look::Neon, (w, h), &mut px, (0, 3), &|| Some(0));
        let mib = |b: isize| (b - base) as f64 / MIB;
        println!(
            "neon a step {out} back: peak {:.1} MiB, held {:.1} MiB",
            mib(PEAK.load(Relaxed)),
            mib(LIVE.load(Relaxed))
        );
    }
}

fn main() {
    let city = busiest();
    if std::env::args().nth(1).as_deref() == Some("zoom") {
        return by_zoom(&city);
    }
    for size in [(1920u32, 1080u32), (3840, 2160)] {
        // Each look in the order the City steps through them.
        for look in std::iter::successors(Some(Look::Ascii), |l| Some(l.next())).take(4) {
            let mut px = vec![0u32; (size.0 * size.1) as usize];
            let mut looks = far();
            let base = LIVE.load(Relaxed);
            PEAK.store(base, Relaxed);
            let all = || None;
            let _ = frames(&mut looks, &city, look, size, &mut px, (0, WARM), &all);
            let (mut t, said) =
                frames(&mut looks, &city, look, size, &mut px, (WARM, FRAMES), &all);
            t.sort_unstable();
            let ms = |us: u64| us as f64 / 1000.0;
            println!(
                "{} {}x{}: median {:.2} ms, 90th {:.2} ms, heap peak {:.1} MiB, held {:.1} MiB, {}",
                look.name(),
                size.0,
                size.1,
                ms(t[FRAMES / 2]),
                ms(t[FRAMES * 9 / 10]),
                (PEAK.load(Relaxed) - base) as f64 / MIB,
                (LIVE.load(Relaxed) - base) as f64 / MIB,
                said.map_or_else(|e| e.to_string(), |_| "drawn".to_string()),
            );
        }
        for look in [Look::Ascii, Look::Neon] {
            match least(&city, look, size) {
                Some(mib) => {
                    println!("{} {}x{}: draws itself from {mib} MiB", look.name(), size.0, size.1)
                }
                None => println!("{} {}x{}: not drawn within 160 MiB", look.name(), size.0, size.1),
            }
        }
    }
}
