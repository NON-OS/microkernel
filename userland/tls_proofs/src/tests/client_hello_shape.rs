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

//! The ClientHello every caller but Tor's link sends is the one curl 8.5.0
//! with OpenSSL 3.0.13 sends for `curl --http1.1 https://localhost/`, read
//! here from that run's capture: the same record and message lengths, the
//! same suites, and the same extensions in the same order with the same
//! bodies, but for the random values and the key share, whose P-256 share
//! the padding makes room for. Tor's link keeps its own hello.

use crate::client_hello_common::client_hello_common;

const CURL: &[u8] = include_bytes!("../fixtures/curl_8_5_openssl_3_0_13_http11_hello.tls");

struct Hello {
    version: u16,
    suites: Vec<u8>,
    compression: Vec<u8>,
    exts: Vec<(u16, Vec<u8>)>,
}

fn u16_at(b: &[u8], at: usize) -> usize {
    usize::from(u16::from_be_bytes([b[at], b[at + 1]]))
}

/// A ClientHello handshake message read into its parts.
fn read(msg: &[u8]) -> Hello {
    assert_eq!(msg[0], 1);
    let b = &msg[4..];
    let mut at = 2 + 32;
    at += 1 + usize::from(b[at]);
    let suites = b[at + 2..at + 2 + u16_at(b, at)].to_vec();
    at += 2 + suites.len();
    let compression = b[at + 1..at + 1 + usize::from(b[at])].to_vec();
    at += 1 + compression.len();
    let end = at + 2 + u16_at(b, at);
    at += 2;
    let mut exts = Vec::new();
    while at < end {
        let (kind, len) = (u16_at(b, at) as u16, u16_at(b, at + 2));
        exts.push((kind, b[at + 4..at + 4 + len].to_vec()));
        at += 4 + len;
    }
    assert_eq!(at, b.len());
    Hello { version: u16_at(b, 0) as u16, suites, compression, exts }
}

fn ours(host: &[u8]) -> Vec<u8> {
    client_hello_common(host, &[1; 32], &[2; 32], &[3; 32], &[4; 65])
}

#[test]
fn the_hello_is_curls_but_for_its_random_values_and_key_share() {
    let (theirs, mine) = (read(&CURL[5..]), read(&ours(b"localhost")));
    assert_eq!(CURL.len(), 517);
    assert_eq!(ours(b"localhost").len(), CURL.len() - 5, "padded to the same 512 bytes");
    let record = crate::record::handshake_record(&ours(b"localhost"));
    assert_eq!(record[..5], CURL[..5], "the same record header");
    assert_eq!(mine.version, theirs.version);
    assert_eq!(mine.suites, theirs.suites);
    assert_eq!(mine.compression, theirs.compression);
    let kinds = |h: &Hello| h.exts.iter().map(|(k, _)| *k).collect::<Vec<_>>();
    assert_eq!(kinds(&mine), kinds(&theirs), "the same extensions in the same order");
    for ((k, a), (_, b)) in mine.exts.iter().zip(&theirs.exts) {
        if *k != 51 && *k != 21 {
            assert_eq!(a, b, "extension {k}");
        }
    }
    // Both key shares lead with X25519; ours adds P-256 after it.
    let share = |h: &Hello| h.exts.iter().find(|(k, _)| *k == 51).unwrap().1.clone();
    assert_eq!(share(&theirs)[2..6], [0x00, 0x1d, 0x00, 0x20]);
    assert_eq!(share(&mine)[2..6], [0x00, 0x1d, 0x00, 0x20]);
    assert_eq!(share(&mine)[38..42], [0x00, 0x17, 0x00, 0x41]);
}

// What JA3 reads, field for field: version, suites, extensions, groups and
// point formats, the same string for both.
#[test]
fn its_ja3_is_curls() {
    fn ja3(h: &Hello) -> String {
        let list = |b: &[u8]| {
            (0..b.len() / 2).map(|i| u16_at(b, 2 * i).to_string()).collect::<Vec<_>>().join("-")
        };
        let ext = |k: u16| h.exts.iter().find(|(x, _)| *x == k).map(|(_, b)| b.clone()).unwrap();
        let kinds = h.exts.iter().map(|(k, _)| k.to_string()).collect::<Vec<_>>().join("-");
        let points = ext(11)[1..].iter().map(|p| p.to_string()).collect::<Vec<_>>().join("-");
        format!("{},{},{},{},{}", h.version, list(&h.suites), kinds, list(&ext(10)[2..]), points)
    }
    assert_eq!(ja3(&read(&ours(b"localhost"))), ja3(&read(&CURL[5..])));
}

#[test]
fn an_address_is_sent_no_server_name_and_a_long_name_no_padding() {
    for host in [&b"192.0.2.7"[..], b"2001:db8::1"] {
        assert!(read(&ours(host)).exts.iter().all(|(k, _)| *k != 0), "{host:?}");
    }
    assert!(read(&ours(b"1.2.3.example")).exts.iter().any(|(k, _)| *k == 0));
    // OpenSSL pads only a hello under 512 bytes; a longer one goes as it is.
    let long = [b'a'; 200];
    let hello = read(&ours(&long));
    assert!(hello.exts.iter().all(|(k, _)| *k != 21));
    assert!(ours(&long).len() > 512);
    for len in 1..=150 {
        let host = vec![b'h'; len];
        let n = ours(&host).len();
        assert!(n >= 512, "{len}: {n}, never left between 256 and 511");
    }
}

// Tor's link sends what it always has: ChaCha20 then AES-128, five
// extensions, and no padding.
#[test]
fn tors_link_keeps_its_own_hello() {
    let link = read(&crate::client_hello::client_hello(
        b"10.0.0.1",
        &[1; 32],
        &[2; 32],
        &[3; 32],
        &[4; 65],
    ));
    assert_eq!(link.suites, [0x13, 0x03, 0x13, 0x01]);
    assert_eq!(link.exts.iter().map(|(k, _)| *k).collect::<Vec<_>>(), [0, 43, 10, 13, 51]);
    let connect = include_str!("../../../nonos_tls/src/stream/connect.rs");
    assert!(connect.contains("open(io, sni, None, None, true)"), "Tor's link sends that hello");
}
