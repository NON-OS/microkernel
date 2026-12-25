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

//! Hostile server flights, sealed under real handshake keys by the played
//! server of `hostile_flight.rs`: EncryptedExtensions with unknown or
//! overlong extensions, Certificate lists and entries whose lengths run
//! past their ends, DER nested wrongly, too deep or of the wrong length,
//! CertificateVerify and Finished out of place, records of one byte, cut,
//! flipped, alerts and unsealed tails. Each ends as `fixtures/hostile.txt`
//! lists, none verifies, the page's reason names an unreadable leaf as one,
//! and a read holds no more than a bound of the flight's size at once.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

use crate::cert_problem::CertProblem;
use crate::handshake_state::{HandshakeState, Progress, Start};
use crate::hostile_flight::{from_input, server, HOST, NOW};

/* What a read of a flight of `n` bytes may hold at once: the messages it
decrypted and the Certificate kept from them, each at most the flight,
with the record opened on the way, and the chain walk's own room. */
fn bound(n: usize) -> usize {
    4 * n + 256 * 1024
}

/* Each line: the seed's name, how far it comes, the page's reason, and
the seed itself in hex (a flags byte, a size byte, handshake messages). */
const LIST: &str = include_str!("../fixtures/hostile.txt");

fn seeds() -> Vec<(String, String, String, Vec<u8>)> {
    let rows = LIST.lines().map(|l| l.split(' ').map(String::from).collect::<Vec<_>>());
    rows.map(|w| (w[0].clone(), w[1].clone(), w[2].clone(), hex(&w[3]))).collect()
}

fn hex(s: &str) -> Vec<u8> {
    let digit = |c: u8| (c as char).to_digit(16).expect("hex") as u8;
    s.as_bytes().chunks(2).map(|p| digit(p[0]) << 4 | digit(p[1])).collect()
}

fn seed(name: &str) -> Vec<u8> {
    seeds().into_iter().find(|s| s.0 == name).expect("a listed seed").3
}

/// How far `flight` came, read whole, and the page's reason for it.
fn read(name: &str, flight: &[u8]) -> (Progress, Option<CertProblem>) {
    let base = NOW_HELD.with(Cell::get);
    PEAK.with(|p| p.set(base));
    let Start::Ready(mut state) = HandshakeState::begin(&server().client, flight) else {
        panic!("{name}: the hello did not key");
    };
    let progress = state.advance(flight);
    for chain in [true, false] {
        assert!(state.verify(HOST, NOW, chain).is_err(), "{name} verified unsigned");
    }
    let problem = state.page_problem(HOST, NOW);
    let peak = PEAK.with(Cell::get) - base;
    assert!(peak <= bound(flight.len()), "{name}: held {peak} bytes for {}", flight.len());
    (progress, problem)
}

#[test]
fn every_hostile_flight_ends_as_listed() {
    let rows = seeds();
    assert_eq!(rows.len(), 37, "the seeds hostile.txt lists");
    for (name, want, reason, raw) in rows {
        let flight = from_input(&raw).expect("a flags and a size byte");
        let (progress, problem) = read(&name, &flight);
        let said = match progress {
            Progress::Complete(end) => {
                assert!(end <= flight.len(), "{name}: complete past the bytes");
                String::from("Complete")
            }
            other => format!("{other:?}"),
        };
        assert_eq!(said, want, "{name}");
        assert_eq!(problem.map_or(String::from("None"), |p| format!("{p:?}")), reason, "{name}");
    }
}

#[test]
fn a_flight_read_in_parts_ends_where_it_does_whole() {
    for (name, _, _, raw) in seeds() {
        let flight = from_input(&raw).unwrap();
        let whole = read(&name, &flight).0;
        for cut in [flight.len() / 3, flight.len() / 2, flight.len() - 1] {
            let Start::Ready(mut state) = HandshakeState::begin(&server().client, &flight[..cut])
            else {
                continue;
            };
            let _ = state.advance(&flight[..cut]);
            assert_eq!(state.advance(&flight), whole, "{name} cut at {cut}");
        }
    }
}

#[test]
fn the_real_chain_is_refused_for_its_own_host_as_an_unknown_authority() {
    let flight = from_input(&seed("cert_real_chain_unsigned")).unwrap();
    let Start::Ready(mut state) = HandshakeState::begin(&server().client, &flight) else {
        panic!("keyed")
    };
    assert!(matches!(state.advance(&flight), Progress::Complete(_)));
    assert!(state.verify(b"nonos.software", NOW, true).is_err());
    assert_eq!(state.cert_problem(b"nonos.software", NOW), Some(CertProblem::UnknownIssuer));
    assert_eq!(state.page_problem(b"nonos.software", NOW), Some(CertProblem::UnknownIssuer));
}

#[test]
fn a_flight_at_the_browser_cap_holds_only_its_bound() {
    /* 512 KB of handshake bytes in full records, one message that never
    ends: the most the browser takes before it calls the flight too large. */
    let mut msgs = vec![8u8, 0xff, 0xff, 0xff];
    msgs.resize(512 * 1024 - 4096, 0x41);
    let mut input = vec![crate::hostile_flight::SPLIT, 255];
    input.extend_from_slice(&msgs);
    let s = server();
    let flight = crate::hostile_flight::flight(s, input[0], 16 * 1024, &input[2..]);
    assert_eq!(read("cap", &flight).0, Progress::Incomplete);
}

thread_local! {
    static NOW_HELD: Cell<usize> = const { Cell::new(0) };
    static PEAK: Cell<usize> = const { Cell::new(0) };
}

/* Counts what this thread holds, so the peak of one read is its own. */
struct Counting;

// SAFETY: every call passes through to the system allocator unchanged;
// the counters are this thread's own and never allocate.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        note(l.size() as isize);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        note(-(l.size() as isize));
        System.dealloc(p, l)
    }
    /* A move holds both blocks for a moment: the new one counts first. */
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        note(n as isize);
        note(-(l.size() as isize));
        System.realloc(p, l, n)
    }
}

#[global_allocator]
static ALLOC: Counting = Counting;

fn note(d: isize) {
    let _ = NOW_HELD.try_with(|now| {
        let v = now.get().saturating_add_signed(d);
        now.set(v);
        let _ = PEAK.try_with(|p| p.set(p.get().max(v)));
    });
}

#[test]
fn a_leaf_that_is_no_certificate_is_unreadable_on_the_page_alone() {
    /* cert_problem, which other callers read, says what it always said; the
    browser's page_problem says such a leaf could not be read. */
    for name in ["cert_der_indefinite_length", "cert_der_nested_deep", "cert_der_zero_length"] {
        let flight = from_input(&seed(name)).unwrap();
        let Start::Ready(mut state) = HandshakeState::begin(&server().client, &flight) else {
            panic!("{name}: keyed")
        };
        let _ = state.advance(&flight);
        assert_eq!(state.cert_problem(HOST, NOW), Some(CertProblem::NameMismatch), "{name}");
        assert_eq!(state.page_problem(HOST, NOW), Some(CertProblem::Unreadable), "{name}");
    }
}
