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

//! Any run of renames rename(2) allows over the family's file copies
//! (file/held/cache/names.rs, as it ships), checked after every step against
//! a plain list kept by path components: every copy under a renamed name
//! moves with it, a copy at the name it lands on is replaced, and a copy
//! whose name only begins the same stays where it is.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_capsule_linux_proofs::linux::file::held_cache::{held, hold, names::renamed};

const PATHS: [&[u8]; 8] = [b"/h", b"/h/f", b"/h/f/g", b"/h/fx", b"/hx", b"/t", b"/t/f", b"/t/h"];

fn parts(p: &[u8]) -> Vec<&[u8]> {
    p.split(|&b| b == b'/').filter(|c| !c.is_empty()).collect()
}

/// `path` with `from` taken to `to`, when `path` is `from` or under it.
fn moved(path: &[u8], from: &[u8], to: &[u8]) -> Option<Vec<u8>> {
    let (p, f) = (parts(path), parts(from));
    if p.len() < f.len() || p[..f.len()] != f[..] {
        return None;
    }
    let mut out = to.to_vec();
    for c in &p[f.len()..] {
        out.push(b'/');
        out.extend_from_slice(c);
    }
    Some(out)
}

fn under(path: &[u8], dir: &[u8]) -> bool {
    path != dir && moved(path, dir, dir).is_some()
}

fuzz_target!(|data: &[u8]| {
    let Some((&mask, steps)) = data.split_first() else { return };
    let start: Vec<&[u8]> =
        PATHS.iter().enumerate().filter(|(i, _)| mask >> i & 1 == 1).map(|(_, p)| *p).collect();
    hold(&start);
    let mut model: Vec<(Vec<u8>, Vec<u8>)> =
        start.iter().map(|p| (p.to_vec(), p.to_vec())).collect();
    for pair in steps.chunks_exact(2) {
        let (from, to) =
            (PATHS[pair[0] as usize % PATHS.len()], PATHS[pair[1] as usize % PATHS.len()]);
        /* What rename(2) takes: a name that is there, onto a name not under
         * it and not a directory with something in it. */
        let there = model.iter().any(|(_, p)| p == from || under(p, from));
        if !there || from == to || under(to, from) || model.iter().any(|(_, p)| under(p, to)) {
            continue;
        }
        renamed(from, to);
        model.retain(|(_, p)| p != to);
        for (_, p) in model.iter_mut() {
            if let Some(n) = moved(p, from, to) {
                *p = n;
            }
        }
        model.sort();
        assert_eq!(
            held(),
            model,
            "{:?} to {:?}",
            String::from_utf8_lossy(from),
            String::from_utf8_lossy(to)
        );
    }
    hold(&[]);
});
