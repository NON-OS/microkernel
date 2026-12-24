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
//! A boot with no network, cold: the loop sleeps until the next directory
//! A name sent over Tor is resolved by the exit and nowhere else. The route
//! link's CONNECT carries it as a name, the SOCKS front of net.anon reads
//! back those same bytes, and the BEGIN it asks the exit with is that name
//! and port; net.anon has no way to ask net.dns at all.

use std::fs;
use std::path::Path;

use crate::begin::body;
use crate::request::connect;
use crate::route_socks::connect_request;

/// The host and port a CONNECT from the route link reaches net.anon as.
fn front(host: &str, port: u16) -> (Vec<u8>, u16) {
    let ask = connect_request(host, port).expect("a name SOCKS carries");
    match connect(&ask) {
        Some(Ok((got, at, taken))) => {
            assert_eq!(taken, ask.len(), "{host}: the whole request is read");
            (got, at)
        }
        other => panic!("{host}: not a CONNECT net.anon takes: {other:?}"),
    }
}

#[test]
fn a_name_reaches_the_exit_as_the_name_it_was_asked_by() {
    let longest = format!("{}.example", "a".repeat(240));
    for host in ["example.com", "nonos.systems", "a.b.c.d.example.org", longest.as_str()] {
        let (got, port) = front(host, 443);
        assert_eq!((got.as_slice(), port), (host.as_bytes(), 443));
        let begin = body(&got, port).expect("fits a relay cell");
        let addr = format!("{host}:443\0");
        assert!(begin.starts_with(addr.as_bytes()), "{host}: BEGIN asks for another host");
    }
}

/*
 * A name of digits is still a name: the route link never turns a host into
 * an address of its own reading, so the exit is asked what was typed.
 */
#[test]
fn a_host_written_as_an_address_still_goes_by_name() {
    let ask = connect_request("10.0.0.1", 80).expect("carried");
    assert_eq!(ask[3], 3, "the host goes as a name");
    let (got, _) = front("10.0.0.1", 80);
    assert_eq!(got, b"10.0.0.1");
}

/// Every Rust file under `dir`, as (path, text).
fn sources(dir: &Path, out: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).expect("source dir") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            let text = fs::read_to_string(&path).expect("source");
            out.push((path.display().to_string(), text));
        }
    }
}

/*
 * The SOCKS front hands every name to the exit, and nothing in net.anon
 * looks up the name service or speaks DNS: a lookup here would name the
 * host in the clear, on the path the circuit is built to hide it from.
 */
#[test]
fn net_anon_never_asks_the_name_service() {
    let mut files = Vec::new();
    sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../capsule_net_anon/src"), &mut files);
    assert!(files.len() > 50, "the capsule sources were found");
    for (path, text) in &files {
        for word in ["b\"net.dns\"", "resolve_a(", "OP_RESOLVE"] {
            assert!(!text.contains(word), "{path}: {word}");
        }
    }
}
