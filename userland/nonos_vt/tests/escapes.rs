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

//! The escape-sequence parser against the seeds in `corpus/escapes.txt`:
//! every seed cut short at every byte, seeds mixed into each other, the
//! same stream fed whole, byte by byte and in random pieces, and sequences
//! grown to a quarter megabyte (`escapes_memory.rs` to half of one).
//! None may panic or leave the screen unsound, a stream must draw the same
//! however its reads were cut, and after CAN and RIS the screen must be the
//! one a fresh terminal shows.

#[path = "support/check.rs"]
mod check;
#[path = "support/corpus.rs"]
mod corpus;
#[path = "support/huge.rs"]
mod huge;
#[path = "support/rng.rs"]
mod rng;

use check::check;
use corpus::seeds;
use huge::{huge, HUGE};
use nonos_vt::Term;
use rng::Rng;

/// CAN ends whatever sequence was open, RIS resets the screen, then text.
const RECOVER: &[u8] = b"\x18\x1bcok";

fn fresh(cols: usize, rows: usize) -> (Vec<String>, (usize, usize)) {
    let mut t = Term::new(cols, rows, 50);
    t.feed(b"ok");
    let c = t.cursor();
    (t.screen_text(), (c.x, c.y))
}

fn recovers(t: &mut Term, what: &str) {
    t.feed(RECOVER);
    check(t);
    let c = t.cursor();
    let want = fresh(t.cols(), t.rows());
    assert_eq!((t.screen_text(), (c.x, c.y)), want, "{what}: not back to a fresh screen");
}

#[test]
fn the_corpus_has_its_seeds() {
    let s = seeds();
    assert!(s.len() >= 68, "{} seeds", s.len());
    assert_eq!(corpus::decode(r"\e[\s\x07\\"), b"\x1b[ \x07\\");
}

#[test]
fn every_seed_cut_at_every_byte_recovers() {
    for (n, seed) in seeds().iter().enumerate() {
        for cut in 0..=seed.len() {
            let mut t = Term::new(40, 12, 50);
            t.feed(&seed[..cut]);
            check(&mut t);
            recovers(&mut t, &format!("seed {n} cut at {cut}"));
        }
    }
}

/// Seeds cut short and joined, so a sequence left open runs into the next.
fn mixed(r: &mut Rng, all: &[Vec<u8>], pieces: usize) -> Vec<u8> {
    let mut out = Vec::new();
    for _ in 0..pieces {
        let s = &all[(r.next() % all.len() as u64) as usize];
        let cut =
            if r.next().is_multiple_of(3) { (r.next() as usize) % (s.len() + 1) } else { s.len() };
        out.extend_from_slice(&s[..cut]);
    }
    out
}

fn state(t: &mut Term) -> (Vec<String>, (usize, usize), String, Vec<u8>) {
    let c = t.cursor();
    (t.screen_text(), (c.x, c.y), t.title().to_string(), t.take_replies())
}

#[test]
fn a_stream_draws_the_same_however_it_is_cut() {
    let all = seeds();
    let mut r = Rng::new(0xE5C);
    for round in 0..300 {
        let n = 1 + (r.next() % 24) as usize;
        let stream = mixed(&mut r, &all, n);
        let (cols, rows) = (2 + (r.next() % 90) as usize, 1 + (r.next() % 30) as usize);
        let mut whole = Term::new(cols, rows, 50);
        whole.feed(&stream);
        let mut bytes = Term::new(cols, rows, 50);
        for b in &stream {
            bytes.feed(core::slice::from_ref(b));
        }
        let mut pieces = Term::new(cols, rows, 50);
        let mut rest = &stream[..];
        while !rest.is_empty() {
            let n = 1 + (r.next() as usize) % rest.len();
            pieces.feed(&rest[..n]);
            rest = &rest[n..];
        }
        let want = state(&mut whole);
        assert_eq!(state(&mut bytes), want, "round {round}: byte by byte");
        assert_eq!(state(&mut pieces), want, "round {round}: in pieces");
        for t in [&mut whole, &mut bytes, &mut pieces] {
            check(t);
            recovers(t, &format!("round {round}"));
        }
    }
}

#[test]
fn mixed_seeds_with_the_host_acting_between_keep_the_screen_sound() {
    let all = seeds();
    let mut r = Rng::new(0x5EED);
    let mut t = Term::new(80, 24, 200);
    for round in 0..3000 {
        let n = 1 + (r.next() % 6) as usize;
        t.feed(&mixed(&mut r, &all, n));
        check::poke(&mut t, &mut r, round);
        check(&mut t);
    }
    recovers(&mut t, "after the mix");
}

#[test]
fn a_sequence_grown_long_is_survived() {
    for &(name, head, body, tail) in HUGE {
        let stream = huge(head, body, tail, 256 << 10);
        let mut t = Term::new(80, 24, 200);
        for chunk in stream.chunks(4096) {
            t.feed(chunk);
        }
        check(&mut t);
        // Text after the sequence is drawn, unless the sequence was left
        // open: then only CAN or ESC gets the terminal back.
        recovers(&mut t, name);
    }
}
