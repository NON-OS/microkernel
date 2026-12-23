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
//! Making a wallet, the keyring's own source driven by the window's own:
//! answers lost at every step, the window or the keyring gone at every
//! step, and two requests at once. One request is one wallet each time.

use nonos_hd::bip39::MAX_WORDS;

use crate::making::{Maker, Making, Next};
use crate::protocol::{EBUSY, EINPROGRESS, EINVAL};
use crate::server::new_wallet::{create, Phrase};
use crate::server::new_words::{slice, Drawn, DRY, MOST, SLICE_MS};
use crate::store::{KeyType, Store};

/// sha256("nonos lonewolf tag vector 48"), whose words carry the tag.
const TAGGED: [u8; 32] = [
    0xf1, 0xa6, 0xec, 0x8e, 0x5f, 0x8f, 0xf0, 0xb4, 0x87, 0x15, 0xf2, 0x7f, 0xa8, 0x42, 0x70, 0x70,
    0xd0, 0x67, 0x42, 0xc5, 0xf5, 0x31, 0xe2, 0x39, 0x0c, 0x25, 0x9b, 0x6f, 0xe8, 0x81, 0xb2, 0xa8,
];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Lost {
    Request,
    Answer,
}

/// The keyring behind a wire that loses one call. Its words are found at
/// the third slice, and each wallet it makes has other words.
struct Wire {
    store: Store,
    slices: u16,
    made: Vec<(u32, Phrase)>,
    calls: usize,
    lose: Option<(usize, Lost)>,
    pid: u32,
    words: Phrase,
}

impl Wire {
    fn new(lose: Option<(usize, Lost)>) -> Wire {
        let words = [0; MAX_WORDS];
        Wire { store: Store::new(), slices: 0, made: vec![], calls: 0, lose, pid: 70, words }
    }

    fn serve(&mut self, ticket: u64) -> Result<(u32, Phrase), i32> {
        let mut words = [0; MAX_WORDS];
        let (slices, made, pid) = (&mut self.slices, &mut self.made, self.pid);
        let held = made.clone();
        let id = create(
            &mut self.store,
            (pid, ticket),
            &mut words,
            |w| {
                *slices += 1;
                if *slices % 3 != 0 {
                    return Drawn::More;
                }
                *w = [*slices; MAX_WORDS];
                Drawn::Words
            },
            |store, w| {
                let id =
                    store.store(KeyType::Secp256k1Eth, &[7; 32], pid, 0, 9).map_err(|_| -28)?;
                made.push((id, *w));
                Ok(id)
            },
            |_, id, w| {
                let kept = held.iter().find(|(i, _)| *i == id);
                kept.map(|(_, k)| *w = *k).is_some()
            },
        )?;
        Ok((id, words))
    }

    /// Whether this call's request or answer is lost.
    fn lost(&mut self, which: Lost) -> bool {
        self.lose == Some((self.calls, which))
    }
}

impl Maker for Wire {
    fn ask(&mut self, ticket: u64) -> Result<u32, i32> {
        self.calls += 1;
        if self.lost(Lost::Request) {
            return Err(-11);
        }
        let served = self.serve(ticket);
        if self.lost(Lost::Answer) {
            return Err(-11);
        }
        let (id, words) = served?;
        self.words = words;
        Ok(id)
    }

    fn address(&mut self, id: u32) -> Result<[u8; 20], i32> {
        self.calls += 1;
        if self.lost(Lost::Request) || self.lost(Lost::Answer) {
            return Err(-11);
        }
        Ok([id as u8; 20])
    }

    fn forget(&mut self, id: u32) -> bool {
        self.store.delete(id, self.pid).is_ok()
    }
}

/// Step until the wallet is in hand; the person presses again when asked.
fn run(making: &mut Making, wire: &mut Wire) -> u32 {
    for _ in 0..64 {
        match making.step(wire) {
            Next::Made { id, .. } => return id,
            Next::Quiet => making.resume(0),
            Next::Again => {}
            other => panic!("{other:?}"),
        }
    }
    panic!("never made")
}

/// Three slices and the address are four calls; one past them loses none.
#[test]
fn a_call_lost_at_any_step_makes_one_wallet_and_shows_its_words() {
    for step in 1..=5 {
        for which in [Lost::Request, Lost::Answer] {
            let mut wire = Wire::new(Some((step, which)));
            let id = run(&mut Making::new(41, 0), &mut wire);
            assert_eq!(wire.made.len(), 1, "{which:?} lost at call {step}");
            assert_eq!(wire.made[0], (id, wire.words), "the words shown are its own");
        }
    }
}

#[test]
fn a_silent_keyring_pauses_the_request_and_the_next_press_goes_on() {
    struct Dead;
    impl Maker for Dead {
        fn ask(&mut self, _: u64) -> Result<u32, i32> {
            Err(-11)
        }
        fn address(&mut self, _: u32) -> Result<[u8; 20], i32> {
            Err(-11)
        }
        fn forget(&mut self, _: u32) -> bool {
            false
        }
    }
    let mut making = Making::new(41, 0);
    assert_eq!([(); 3].map(|()| making.step(&mut Dead)), [Next::Again, Next::Again, Next::Quiet]);
    assert!(!making.running, "it is not asked for ever");
    making.resume(5);
    let mut wire = Wire::new(None);
    run(&mut making, &mut wire);
    assert_eq!((making.ticket, wire.made.len()), (41, 1));
}

/// The window ends at each step: what the keyring made for it is dropped
/// with its pid, and the next window's request makes its own.
#[test]
fn a_window_gone_at_any_step_leaves_no_wallet_nobody_saw() {
    for step in 0..=4 {
        let mut wire = Wire::new(None);
        let mut making = Making::new(41, 0);
        for _ in 0..step {
            let _ = making.step(&mut wire);
        }
        wire.pid = 71;
        wire.store.drop_ended(|pid| pid == 71);
        assert_eq!(wire.store.made(70), None);
        let id = run(&mut Making::new(41, 0), &mut wire);
        assert!(wire.store.made(71) == Some((41, id)) && wire.store.metadata(id, 71).is_ok());
    }
}

/// The keyring starts over at each step: the same request goes on there.
#[test]
fn a_keyring_started_over_at_any_step_still_makes_one() {
    for step in 0..=3 {
        let mut wire = Wire::new(None);
        let mut making = Making::new(41, 0);
        for _ in 0..step {
            let _ = making.step(&mut wire);
        }
        (wire.store, wire.made, wire.slices) = (Store::new(), vec![], 0);
        run(&mut making, &mut wire);
        assert_eq!(wire.made.len(), 1);
    }
}

#[test]
fn two_requests_at_once_make_one_wallet() {
    let mut wire = Wire::new(None);
    let (mut one, mut two) = (Making::new(41, 0), Making::new(42, 0));
    let id = run(&mut one, &mut wire);
    assert_eq!(two.step(&mut wire), Next::Refused(EBUSY));
    assert_eq!((run(&mut one, &mut wire), wire.made.len()), (id, 1));
    /* Removed, it no longer stands in the way. */
    assert!(wire.forget(id));
    assert_ne!(run(&mut two, &mut wire), id);
}

#[test]
fn the_words_of_a_request_that_cannot_be_read_back_are_refused() {
    let mut wire = Wire::new(None);
    let id = run(&mut Making::new(41, 0), &mut wire);
    wire.made.clear();
    assert_eq!(Making::new(41, 0).step(&mut wire), Next::Refused(EINVAL));
    assert!(wire.store.metadata(id, 70).is_ok());
    assert_ne!(EINPROGRESS, -11, "looking and silence are told apart");
}

/// Only a source that gives nothing is counted: any number of draws that
/// are filled and not tagged asks for another slice.
#[test]
fn untagged_draws_never_count_as_no_randomness() {
    let mut words = [0; MAX_WORDS];
    let plain = |e: &mut [u8; 32]| {
        *e = [1; 32];
        true
    };
    assert_eq!(slice(&mut words, plain, || 0, || ()), Drawn::More, "{MOST} draws in one slice");
    assert_eq!(slice(&mut words, |_| false, || 0, || ()), Drawn::Dry);
    let mut n = 0;
    let nearly = |e: &mut [u8; 32]| {
        n += 1;
        *e = [1; 32];
        n % DRY == 0
    };
    assert_eq!(slice(&mut words, nearly, || 0, || ()), Drawn::More);
    let found = |e: &mut [u8; 32]| {
        *e = TAGGED;
        true
    };
    assert_eq!(slice(&mut words, found, || 0, || ()), Drawn::Words);
}

/// A slice ends on time however slow a draw is, inside the window's wait.
#[test]
fn a_slice_ends_inside_the_wait_of_the_window() {
    for draw_ms in [1, 10, 100] {
        let clock = core::cell::Cell::new(0i64);
        let mut words = [0; MAX_WORDS];
        let slow = |e: &mut [u8; 32]| {
            clock.set(clock.get() + draw_ms);
            *e = [1; 32];
            true
        };
        assert_eq!(slice(&mut words, slow, || clock.get(), || ()), Drawn::More);
        assert!(clock.get() >= SLICE_MS);
        assert!((clock.get() as u64) < crate::keyring_wait::KEYRING_TIMEOUT_MS / 2);
    }
}
