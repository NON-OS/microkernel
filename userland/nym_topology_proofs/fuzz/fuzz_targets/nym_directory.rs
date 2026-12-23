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

//! The directory answer net.nym reads to pick its route, compiled from the
//! capsule by nym_topology_proofs. None of its readers panics. Every object
//! it splits out is a braced piece of the text, no more of them than asked;
//! every node it admits has a public address, ports in range and a layer
//! fitting its role, a mix no TLS entry and a gateway the one its record
//! names; an exit filter that refuses all admits no exit; and
//! the HTTP reader gives a body no longer than the answer it came in.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nym_topology_proofs::directory_sync::api::node::parse_node;
use nym_topology_proofs::directory_sync::api::tls_entry::tls_entry;
use nym_topology_proofs::directory_sync::api::{node_objects, objects};
use nym_topology_proofs::directory_sync::described::parse_described;
use nym_topology_proofs::directory_sync::exit_address::parse_address;
use nym_topology_proofs::directory_sync::http::parse::body;
use nym_topology_proofs::json::{find_key, read_bytes, read_string, read_u64};
use nym_topology_proofs::topology::Role;

const CAP: usize = 64;

/// The RFC 6890 blocks no route may dial, and multicast and reserved above,
/// written as prefixes apart from the capsule's own test so a slip in that
/// test shows here.
const SPECIAL: [([u8; 4], u32); 13] = [
    ([0, 0, 0, 0], 8),
    ([10, 0, 0, 0], 8),
    ([100, 64, 0, 0], 10),
    ([127, 0, 0, 0], 8),
    ([169, 254, 0, 0], 16),
    ([172, 16, 0, 0], 12),
    ([192, 0, 0, 0], 24),
    ([192, 0, 2, 0], 24),
    ([192, 168, 0, 0], 16),
    ([198, 18, 0, 0], 15),
    ([198, 51, 100, 0], 24),
    ([203, 0, 113, 0], 24),
    ([224, 0, 0, 0], 3),
];

fn special(ip: [u8; 4]) -> bool {
    let ip = u32::from_be_bytes(ip);
    SPECIAL.iter().any(|&(net, len)| (ip ^ u32::from_be_bytes(net)) >> (32 - len) == 0)
}

fn inside(outer: &[u8], piece: &[u8]) -> bool {
    let (o, p) = (outer.as_ptr() as usize, piece.as_ptr() as usize);
    p >= o && p + piece.len() <= o + outer.len()
}

fn braced(text: &[u8], pieces: &[&[u8]]) {
    assert!(pieces.len() <= CAP, "more objects than the cap");
    for p in pieces {
        assert!(inside(text, p), "an object outside the text");
        assert!(p.first() == Some(&b'{') && p.last() == Some(&b'}'), "an object not braced");
    }
}

fn admitted(obj: &[u8]) {
    for role in [Role::EntryGateway, Role::Mix, Role::ExitGateway] {
        let Some(n) = parse_node(obj, role) else { continue };
        assert!(!special(n.ip), "a node admitted at a special-purpose address");
        assert!(n.port != 0, "a node admitted with port zero");
        if role == Role::Mix {
            assert!((1..=3).contains(&n.layer) && n.tls.is_none(), "a mix out of its layers");
        } else {
            assert!(n.layer == 0 && n.tls == tls_entry(obj), "a gateway's layer or TLS entry");
        }
    }
}

fuzz_target!(|data: &[u8]| {
    let tops = objects(data, CAP);
    braced(data, &tops);
    let nodes = node_objects(data, CAP);
    braced(data, &nodes);
    for obj in tops.iter().chain(nodes.iter()) {
        admitted(obj);
    }
    assert!(parse_described(data, |_| false).is_empty(), "an exit past a filter of none");
    let _ = parse_described(data, |_| true);
    let _ = parse_address(data);
    if let Ok(b) = body(data) {
        assert!(!b.is_empty() && b.len() < data.len(), "a body longer than its answer");
    }
    if let Some(at) = find_key(data, "ip_addresses") {
        assert!(at <= data.len(), "a key found past the text");
    }
    for at in [0, data.len() / 2, data.len()] {
        let _ = (read_string(data, at), read_u64(data, at), read_bytes(data, at));
    }
});
