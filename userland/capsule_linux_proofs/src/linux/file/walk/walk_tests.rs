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

//! Whatever path a guest names and whatever links its tree holds, a walk
//! under a root ends, ends under that root, and ends at a path with no
//! empty name, `.` or `..` left in it: the walk core as it ships, with a
//! link table standing in for those of the guest.

use std::collections::HashMap;

use super::{walk_with, Step};

const NAMES: [&[u8]; 6] = [b"a", b"b", b"..", b".", b"lnk", b"c"];

fn xorshift(s: &mut u64) -> u64 {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    *s
}

fn random_path(s: &mut u64) -> Vec<u8> {
    let mut p = Vec::new();
    if xorshift(s) & 1 == 0 {
        p.push(b'/');
    }
    for _ in 0..(xorshift(s) % 7) {
        p.extend_from_slice(NAMES[(xorshift(s) % NAMES.len() as u64) as usize]);
        p.push(b'/');
        if xorshift(s).is_multiple_of(5) {
            p.push(b'/');
        }
    }
    p
}

fn names_of(p: &[u8]) -> Vec<&[u8]> {
    p.split(|b| *b == b'/').filter(|n| !n.is_empty()).collect()
}

#[test]
fn every_walk_ends_under_its_root_with_no_dot_names() {
    for seed in 1..20_000u64 {
        let mut s = seed;
        let mut links: HashMap<Vec<u8>, Vec<u8>> = HashMap::new();
        for _ in 0..(xorshift(&mut s) % 8) {
            let at = random_path(&mut s);
            let at = if at.first() == Some(&b'/') { at } else { [b"/", &at[..]].concat() };
            let at: Vec<u8> = names_of(&at).iter().flat_map(|n| [&b"/"[..], n].concat()).collect();
            if !at.is_empty() {
                links.insert(at, random_path(&mut s));
            }
        }
        let root: &[u8] = if seed % 3 == 0 { b"/" } else { b"/home/guest" };
        let path = random_path(&mut s);
        let mut steps = 0usize;
        let got = walk_with(
            |at| links.get(at).cloned(),
            root,
            path.clone(),
            seed % 2 == 0,
            |_| {
                steps += 1;
                Ok(())
            },
        )
        .expect("no step is refused");
        let root_names = names_of(root);
        let got_names = names_of(&got);
        assert!(got_names.starts_with(&root_names), "seed {seed}: {:?} left {:?}",
            String::from_utf8_lossy(&got), String::from_utf8_lossy(root));
        assert!(got_names.iter().all(|n| *n != b"." && *n != b".."), "seed {seed}: dot names left");
        assert!(got.first() == Some(&b'/'), "seed {seed}: not absolute");
        assert!(steps < 10_000, "seed {seed}: the walk did not end promptly");
    }
}

/// A loop of links stops at the MAXSYMLINKS of Linux (40) followed links.
#[test]
fn a_loop_of_links_is_followed_at_most_forty_times() {
    let links: HashMap<Vec<u8>, Vec<u8>> =
        [(b"/a".to_vec(), b"/b/".to_vec()), (b"/b".to_vec(), b"/a/".to_vec())].into_iter().collect();
    let mut followed = 0;
    let _ = walk_with(|at| links.get(at).cloned(), b"/", b"/a/".to_vec(), true, |step| {
        if let Step::Link { .. } = step {
            followed += 1;
        }
        Ok(())
    });
    assert_eq!(followed, 40);
}

/// An absolute link target under a root starts from that root, never `/`.
#[test]
fn an_absolute_link_under_a_root_stays_under_it() {
    let links: HashMap<Vec<u8>, Vec<u8>> =
        [(b"/jail/x".to_vec(), b"/../../etc/passwd".to_vec())].into_iter().collect();
    let got = walk_with(|at| links.get(at).cloned(), b"/jail", b"x".to_vec(), true, |_| Ok(())).unwrap();
    assert_eq!(got, b"/jail/etc/passwd".to_vec());
}
