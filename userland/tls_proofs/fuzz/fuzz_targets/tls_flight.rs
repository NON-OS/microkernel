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

//! A server's encrypted flight, sealed under the real handshake keys of a
//! client this target holds: the bytes are the handshake messages after
//! the ServerHello (EncryptedExtensions, Certificate, CertificateVerify,
//! Finished, anything else), cut into records as the first bytes say, with
//! a correct Finished, an alert, a raw tail, a cut or a flipped byte as
//! they ask. Nothing panics, a flight said complete ends inside the bytes,
//! reading it in two parts ends where reading it whole does, no flight
//! verifies (nothing here can sign for the leaf), and a read never holds
//! more than a bound of the flight's size at once.

#![no_main]

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use libfuzzer_sys::fuzz_target;
use tls_proofs::flight::ClientFlight;
use tls_proofs::handshake_state::{HandshakeState, Progress, Start};
use tls_proofs::hostile_flight::{from_input, server, HOST, NOW};

fuzz_target!(|data: &[u8]| {
    let Some(flight) = from_input(data) else { return };
    let s = server();
    let size = data[1];
    let ((start, whole), peak) = measured(|| read(&s.client, &flight));
    assert!(peak <= bound(flight.len()), "held {peak} bytes for {}", flight.len());
    let Some(whole) = whole else {
        assert!(!matches!(start, Some(true)), "a keyed hello read as no state");
        return;
    };
    if let Progress::Complete(end) = whole {
        assert!(end <= flight.len(), "complete at {end} of {}", flight.len());
    }
    /* In two parts, cut where the input says: the same end. */
    let cut = flight.len() * usize::from(size) / 256;
    if let Start::Ready(mut state) = HandshakeState::begin(&s.client, &flight[..cut]) {
        let _ = state.advance(&flight[..cut]);
        assert_eq!(state.advance(&flight), whole, "read in parts at {cut}");
    }
});

/// The progress of `flight` read whole, and whether its hello keyed.
fn read(client: &ClientFlight, flight: &[u8]) -> (Option<bool>, Option<Progress>) {
    let mut state = match HandshakeState::begin(client, flight) {
        Start::Ready(state) => state,
        _ => return (Some(false), None),
    };
    let progress = state.advance(flight);
    assert_eq!(state.advance(flight), progress, "a second look moved");
    for chain in [true, false] {
        assert!(state.verify(HOST, NOW, chain).is_err(), "a flight verified unsigned");
    }
    let _ = (state.cert_problem(HOST, NOW), state.self_signed());
    (Some(true), Some(progress))
}

/* What a read of a flight of `n` bytes may hold at once: the messages it
decrypted and the Certificate kept from them, each at most the flight,
with the record opened on the way, and the chain walk's own room. */
fn bound(n: usize) -> usize {
    4 * n + 256 * 1024
}

/// What `f` returns, and the most it held above where it began.
fn measured<T>(f: impl FnOnce() -> T) -> (T, usize) {
    let base = NOW_HELD.load(Relaxed);
    PEAK.store(base, Relaxed);
    let got = f();
    (got, PEAK.load(Relaxed) - base)
}

static NOW_HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

/* Counts what is held; a fuzz run reads on one thread. */
struct Counting;

// SAFETY: every call passes through to the system allocator unchanged;
// the counters are plain atomics and never allocate.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        held(l.size(), 0);
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        held(0, l.size());
        System.dealloc(p, l)
    }
    /* A move holds both blocks for a moment: the new one counts first. */
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        held(n, 0);
        held(0, l.size());
        System.realloc(p, l, n)
    }
}

#[global_allocator]
static ALLOC: Counting = Counting;

fn held(add: usize, sub: usize) {
    let now = NOW_HELD.load(Relaxed).saturating_add(add).saturating_sub(sub);
    NOW_HELD.store(now, Relaxed);
    PEAK.fetch_max(now, Relaxed);
}
