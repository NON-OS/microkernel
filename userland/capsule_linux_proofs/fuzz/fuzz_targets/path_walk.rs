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

//! The Linux personality's path walk (file/walk/walk_core.rs, as it ships)
//! on a tree and a path a guest chose: up to eight links, each a name and a
//! target, then a root and a path, all from the input. Every walk ends,
//! ends under its root, and leaves no empty name, `.` or `..` in what it
//! returns, however the links loop or climb; it is refused only as a loop
//! or a name too long, and never so when it has no links and fits.

#![no_main]

use std::collections::HashMap;

use libfuzzer_sys::fuzz_target;
use nonos_capsule_linux_proofs::linux::file::walk::walk_with;

fn names(p: &[u8]) -> Vec<&[u8]> {
    p.split(|b| *b == b'/').filter(|n| !n.is_empty()).collect()
}

fn absolute(p: &[u8]) -> Vec<u8> {
    names(p).iter().flat_map(|n| [&b"/"[..], n].concat()).collect()
}

fuzz_target!(|data: &[u8]| {
    let mut parts = data.split(|b| *b == 0);
    let mut links = HashMap::new();
    for _ in 0..8 {
        let (Some(at), Some(to)) = (parts.next(), parts.next()) else { break };
        let at = absolute(at);
        if !at.is_empty() {
            links.insert(at, to.to_vec());
        }
    }
    // A root is always a path a walk already made (openat2's directory,
    // followed), so it holds no `.` or `..` of its own.
    let root: Vec<u8> = names(parts.next().unwrap_or(b"/"))
        .into_iter()
        .filter(|n| *n != b"." && *n != b"..")
        .flat_map(|n| [&b"/"[..], n].concat())
        .collect();
    let root = if root.is_empty() { b"/".to_vec() } else { root };
    let path = parts.next().unwrap_or(b"").to_vec();
    let mut steps = 0usize;
    // Short enough that no walk without links can reach PATH_MAX.
    let short = links.is_empty() && root.len() + path.len() < 4096;
    let got = walk_with(
        |at| links.get(at).cloned(),
        &root,
        path,
        data.len() % 2 == 0,
        |_| {
            steps += 1;
            Ok(())
        },
    );
    // The walk refuses only a loop (ELOOP) or a name too long (ENAMETOOLONG),
    // and neither for a short walk without links.
    let got = match got {
        Ok(got) => got,
        Err(e) => return assert!((e == 40 || e == 36) && !short, "refused with {e}"),
    };
    assert!(names(&got).starts_with(&names(&root)), "the walk left its root");
    assert!(names(&got).iter().all(|n| *n != b"." && *n != b".."), "a dot name left");
    assert_eq!(got.first(), Some(&b'/'));
    assert!(steps <= 64 * (data.len() + 64), "a walk that does not end");
});
