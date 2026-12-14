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

//! A host that rewrites the bytes of a log the tree does not hold: the
//! nullifiers or the notes block of a Transfer, the ciphertext of a Pay,
//! or a Pay past the waiting payments the anchor asks. Read alone, each
//! passes the root, the count and the queue; read as the shield reads,
//! held to a second host, each is refused before the view takes it.

use shield_pool_wallet::{Session, Stop};
use shielded_pool_core::keys::Address;
use shielded_pool_core::record::Record;
use shielded_pool_core::transfer::Action;

use super::pool_agree::SPLIT;
use super::pool_anchor::held;
use super::pool_world_test::make::Two;
use super::pool_world_test::{open, World, ALICE, BOB, PAY, TRANSFER};

#[path = "pool_hostile_queue_test.rs"]
mod queue;

/// Alice is paid 5 and 7, inserts both and pays Bob 4: 8 is hers.
fn spent_world() -> World {
    let (mut w, mut alice, bob) = (World::default(), open(ALICE), open(BOB));
    w.pays(10, &alice, 5);
    w.pays(10, &alice, 7);
    w.settles(11, &mut alice, Action::Insert);
    let to = Address::parse(&bob.address().expect("an address")).expect("parses");
    w.settles(12, &mut alice, Action::Send { to, units: 4 });
    w.pays(13, &alice, 3);
    w.settled();
    w
}

/// The last log of `topic` with `change` made to its data.
fn rewrite(w: &World, topic: &str, change: impl Fn(&mut [u8])) -> World {
    let mut hostile = w.clone();
    let log = hostile.logs.iter_mut().rev().find(|e| e.topic == topic).expect("a log");
    change(&mut log.data);
    hostile
}

/// The record of a Transfer log starts at byte 96 (two heads, a length).
fn nullifiers(data: &mut [u8]) {
    let mut r = Record::decode(&data[96..96 + 1506]).expect("a record");
    r.nf = [[0x42; 32], [0x43; 32]];
    data[96..96 + 1506].copy_from_slice(&r.encode().expect("encodes"));
}

fn notes(data: &mut [u8]) {
    data[96 + 272..96 + 1506].iter_mut().for_each(|b| *b ^= 0x5a);
}

/// The ciphertext of a Pay log starts at byte 128 (three words, a length).
fn ciphertext(data: &mut [u8]) {
    data[128..128 + 1186].iter_mut().for_each(|b| *b ^= 0x5a);
}

fn sync(chain: &mut dyn shield_pool_wallet::Chain, words: &str) -> (Session, Result<u64, Stop>) {
    let mut s = open(words);
    let read = s.sync(chain, &|_, _| {}).map(|r| r.events);
    (s, read)
}

/// What `words` holds in ETH, spendable and pending.
fn eth(s: &Session) -> (u128, u128) {
    s.held().first().map_or((0, 0), |h| (h.spendable, h.pending))
}

#[test]
fn a_rewritten_log_read_alone_passes_the_anchor_and_lies() {
    let w = spent_world();
    let (alice, read) = sync(&mut w.clone(), ALICE);
    assert_eq!((read, eth(&alice)), (Ok(5), (8, 3)), "the truth");
    for (topic, change, words, lie) in [
        (TRANSFER, nullifiers as fn(&mut [u8]), ALICE, (12, 3)),
        (TRANSFER, notes, BOB, (0, 0)),
        (PAY, ciphertext, ALICE, (8, 0)),
    ] {
        let mut hostile = rewrite(&w, topic, change);
        let (s, read) = sync(&mut hostile, words);
        assert_eq!((read, eth(&s)), (Ok(5), lie), "{topic}");
        assert_eq!(held(&mut hostile, &s), Ok(()), "root, count and queue all match");
    }
}

#[test]
fn a_rewritten_log_held_to_a_second_host_is_refused() {
    let w = spent_world();
    for (topic, change, words) in [
        (TRANSFER, nullifiers as fn(&mut [u8]), ALICE),
        (TRANSFER, notes, BOB),
        (PAY, ciphertext, ALICE),
    ] {
        for at in [0, 1] {
            let hostile = rewrite(&w, topic, change);
            let mut two = Two { hostile, honest: w.clone(), at };
            let (s, read) = sync(&mut two, words);
            assert_eq!(read, Err(Stop::Chain(String::from(SPLIT))), "{topic} {at}");
            assert_eq!(eth(&s), (0, 0), "nothing of the page is kept");
        }
    }
}
