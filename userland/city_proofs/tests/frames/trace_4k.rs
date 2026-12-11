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
//! The blocks the City asks its heap for at 4K with motion on, written as a
//! trace for mechanism_proofs to replay against the libc heap itself
//! (heap/replay_tests.rs): the looks D steps to (ASCII, neon, model,
//! blueprint and ASCII) in the 2582x1497 window, the room for the caches as
//! budget.rs gives it on a 128 MiB heap. Written by hand, with
//! `cargo test --release --test frames write_the_4k_trace -- --ignored`.

use std::collections::HashMap;

use nonos_toolkit::design::city_theme::CITY_THEMES;

use super::counted::{live, record};
use super::neon::neon_city;
use crate::city::looks::{Look, Looks};

const TRACE: &str = "../mechanism_proofs/vectors/city_4k_motion.trace";

#[test]
#[ignore]
fn write_the_4k_trace() {
    let (w, h, mib) = (2582u32, 1497u32, 1isize << 20);
    let (city, mut looks) = (neon_city(), Looks::default());
    let mut px = vec![0u32; (w * h) as usize];
    let theme = CITY_THEMES.iter().position(|t| t.persist > 0).unwrap_or(0);
    let base = live();
    let room = |used: isize| Some((128 * mib - 24 * mib - used - 32 * mib).max(0) as usize);
    let _ = record(true);
    let mut look = Look::Ascii;
    for n in 0..5u64 {
        for f in 0..6u64 {
            looks.before(theme, true, room(live() - base));
            looks
                .draw(look, &city, (city.t_ms, (n * 6 + f) * 16), (&mut px, w as usize), (w, h))
                .unwrap();
            looks.grade.apply(&CITY_THEMES[theme], (&mut px, w as usize), (w, h), true);
        }
        look = look.next();
    }
    let events = record(false);
    std::fs::write(TRACE, encode(&events)).expect("the trace written");
}

/// Each event as 13 bytes: the kind (0 alloc, 1 free, 2 realloc), the size,
/// and the ids of the blocks, ids given in the order blocks were made.
fn encode(events: &[(u8, usize, usize, usize)]) -> Vec<u8> {
    let (mut ids, mut next, mut out) = (HashMap::new(), 0u32, Vec::new());
    let mut put = |out: &mut Vec<u8>, k: u8, size: usize, a: u32, b: u32| {
        out.push(k);
        out.extend_from_slice(&(size as u32).to_le_bytes());
        out.extend_from_slice(&a.to_le_bytes());
        out.extend_from_slice(&b.to_le_bytes());
    };
    for &(k, size, p, q) in events {
        match k {
            0 => {
                ids.insert(p, next);
                put(&mut out, 0, size, next, 0);
                next += 1;
            }
            1 => {
                if let Some(id) = ids.remove(&p) {
                    put(&mut out, 1, size, id, 0);
                }
            }
            _ => {
                if let Some(id) = ids.remove(&p) {
                    ids.insert(q, next);
                    put(&mut out, 2, size, id, next);
                    next += 1;
                }
            }
        }
    }
    out
}
