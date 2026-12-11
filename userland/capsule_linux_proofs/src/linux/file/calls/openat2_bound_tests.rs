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

//! openat2 bounded in work: a name of 4095 bytes through a link that
//! names itself two thousand times, under each RESOLVE_ scope, answers
//! within 10 ms, as the path walk ends such a name early (walk/walk_core).

use std::time::{Duration, Instant};

use super::how_linux::{BENEATH, IN_ROOT, NO_SYMLINKS, NO_XDEV};
use super::openat2::check;
use crate::linux::guest::{Fd, Guest, Kind};

const BASE: u64 = 0x10000;
const NAME: u64 = BASE + 0x1800;
const AT_FDCWD: u64 = (-100i64) as u64;

fn guest(rules: u64, name: &[u8]) -> Guest {
    let mut g =
        Guest { base: BASE, mem: vec![0; 0x3000], cwd: b"/home/a".to_vec(), ..Guest::default() };
    g.mem[16..24].copy_from_slice(&rules.to_le_bytes());
    g.mem[0x1800..0x1800 + name.len()].copy_from_slice(name);
    g.fds = (0..3).map(|_| Fd::new(Kind::Free, Vec::new())).collect();
    // Each name of the target is the link again, relative, so every hop
    // asks for two thousand more steps.
    g.links.add(b"/home/a/l".to_vec(), b"l/".repeat(2000)).unwrap();
    g
}

#[test]
fn a_page_of_name_through_a_self_naming_link_answers_at_once_in_every_scope() {
    let name = [b"l/".repeat(2047), b"l".to_vec()].concat();
    assert_eq!(name.len(), 4095);
    for rules in [0, BENEATH, NO_XDEV, IN_ROOT, NO_SYMLINKS] {
        let g = guest(rules, &name);
        let mut best = Duration::MAX;
        let mut answer = Ok(Vec::new());
        for _ in 0..3 {
            let t = Instant::now();
            answer = check(&g, AT_FDCWD, NAME, BASE, 24).map(|(n, _, _)| n);
            best = best.min(t.elapsed());
        }
        assert!(answer.is_err(), "rules {rules:x}: {answer:?}");
        assert!(best < Duration::from_millis(10), "rules {rules:x}: {best:?}");
    }
}
