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

//! A capsule round trip reads only replies sent after its request
//! (NKA-2026-111): the reply inbox is emptied before the request goes out,
//! under the transport lock of the capsule, which every client holds for the
//! whole round trip.

const TRIP: &str = include_str!("../../../src/services/lifecycle/transport/round_trip.rs");

fn at(s: &str) -> usize {
    TRIP.find(s).unwrap_or_else(|| panic!("missing: {s}"))
}

#[test]
fn the_reply_inbox_is_emptied_before_the_request_goes_out() {
    let drain = at("while nonos_inbox::try_dequeue_existing(reply_inbox).is_some() {}");
    assert!(drain < at("nonos_inbox::try_enqueue_strict(&target, msg)"));
    assert!(drain < at("for round in 0..RECV_YIELDS {"));
}

#[test]
fn every_client_holds_its_lock_around_the_round_trip() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../src");
    let mut seen = 0;
    for dir in ["hardware", "security"] {
        for e in walk(&std::path::Path::new(root).join(dir)) {
            let text = std::fs::read_to_string(&e).expect("a source");
            if text.contains("transport::round_trip(") {
                seen += 1;
                assert!(text.contains("lock_yielding("), "{} sends without its lock", e.display());
            }
        }
    }
    assert!(seen >= 16, "{seen} clients");
}

fn walk(dir: &std::path::Path) -> Vec<std::path::PathBuf> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir).expect("a directory") {
        let p = e.expect("an entry").path();
        if p.is_dir() {
            out.extend(walk(&p));
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
    out
}
