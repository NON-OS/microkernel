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

//! Links::follow, the resolver exec uses for a program and its
//! interpreter, bounded in work: a path past PATH_MAX is left as it stands,
//! so a link that grows the path each hop, or two that bounce across a
//! deep path beside a decoy sharing its prefix, answer within 10 ms.

use std::time::{Duration, Instant};

use super::links::Links;

fn quickest(l: &Links, path: &[u8]) -> (Vec<u8>, Duration) {
    let mut best = (Vec::new(), Duration::MAX);
    for _ in 0..3 {
        let t = Instant::now();
        let out = l.follow(path.to_vec(), true);
        best = (out, best.1.min(t.elapsed()));
    }
    best
}

#[test]
fn a_link_that_grows_the_path_each_hop_stops_past_path_max() {
    let l = Links::default();
    l.add(b"/l".to_vec(), [b"l/".repeat(2000), b"x".to_vec()].concat()).unwrap();
    let (out, took) = quickest(&l, b"/l");
    assert!(out.len() > 4096 && out.len() < 3 * 4096, "{}", out.len());
    assert!(took < Duration::from_millis(10), "{took:?}");
}

#[test]
fn two_links_bouncing_across_a_deep_path_beside_a_decoy_answer_at_once() {
    let deep = [b"/".to_vec(), b"y/".repeat(2040)].concat();
    let l = Links::default();
    l.add(b"/x".to_vec(), [deep.clone(), b"x".to_vec()].concat()).unwrap();
    l.add([deep.clone(), b"x".to_vec()].concat(), b"/x".to_vec()).unwrap();
    l.add([deep, b"z".to_vec()].concat(), b"/z".to_vec()).unwrap();
    let (_, took) = quickest(&l, b"/x");
    assert!(took < Duration::from_millis(10), "{took:?}");
}
