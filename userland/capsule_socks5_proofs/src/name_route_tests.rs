// NONOS Operating System (AGPL-3.0-or-later)
//! A name sent over Nym is resolved by the exit and nowhere else. The route
//! link's CONNECT carries it as a name, the handshake of net.socks5 opens a
//! tunnel to that name, and the connect the exit is sent renders the same
//! name and port; neither net.socks5 nor net.nym can ask net.dns at all.

use std::fs;
use std::path::Path;

use crate::conn::{Conn, Dest, Event};
use crate::route_socks::{connect_request, GREETING};
use crate::tunnel::{encode_connect, ENVELOPE_BYTES};

/// The address the exit is asked for when the route link asks for `host`.
fn asked_of_the_exit(host: &str, port: u16) -> Vec<u8> {
    let mut c = Conn::new();
    let _ = c.on_client(&GREETING);
    let ask = connect_request(host, port).expect("a name SOCKS carries");
    let dest = match c.on_client(&ask) {
        Event::Open(d) => d,
        _ => panic!("{host}: no tunnel opened"),
    };
    assert!(matches!(dest, Dest::Domain { .. }), "{host}: the tunnel is opened by name");
    let mut out = [0u8; 512];
    let n = encode_connect(1, &dest, &mut out).expect("fits");
    let req = &out[ENVELOPE_BYTES..n];
    let len = u16::from_be_bytes([req[10], req[11]]) as usize;
    req[12..12 + len].to_vec()
}

#[test]
fn a_name_reaches_the_exit_as_the_name_it_was_asked_by() {
    let longest = format!("{}.example", "a".repeat(240));
    for host in ["example.com", "nonos.systems", "a.b.c.d.example.org", longest.as_str()] {
        assert_eq!(asked_of_the_exit(host, 443), format!("{host}:443").into_bytes());
    }
}

/*
 * A host written as digits goes by name too: the route link never turns a
 * host into an address of its own reading.
 */
#[test]
fn a_host_written_as_an_address_still_goes_by_name() {
    assert_eq!(asked_of_the_exit("10.0.0.1", 80), b"10.0.0.1:80");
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
 * A lookup on the Nym path would name the host in the clear, on the path
 * the mixnet is there to hide it from, so neither capsule of it holds one.
 */
#[test]
fn the_nym_path_never_asks_the_name_service() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for capsule in ["capsule_socks5", "capsule_net_nym"] {
        let mut files = Vec::new();
        sources(&root.join(capsule).join("src"), &mut files);
        assert!(files.len() > 20, "{capsule}: the sources were found");
        for (path, text) in &files {
            for word in ["b\"net.dns\"", "resolve_a(", "OP_RESOLVE"] {
                assert!(!text.contains(word), "{path}: {word}");
            }
        }
    }
}
