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

//! The tree read is held to the root and the count the pool keeps, and the
//! queue is asked of the same oldest payments whatever wallet asks.

use shield_pool_wallet::{Pool, Session};
use stark8::keccak::keccak256;

use super::super::pool_fake_test::{fake, word_text};
use super::super::pool_world_test::{open, World, ALICE, BOB};
use super::{asked, held, held_or_forget, HIDDEN, MOVED, QUEUED};

const WORDS: &str = "legal winner thank year wave sausage worth useful legal winner thank yellow";

fn selector(signature: &str) -> String {
    keccak256(signature.as_bytes())[..4].iter().map(|b| format!("{b:02x}")).collect()
}

fn count(n: u64) -> [u8; 32] {
    let mut w = [0u8; 32];
    w[24..].copy_from_slice(&n.to_be_bytes());
    w
}

fn session() -> Session {
    Session::open(WORDS, Pool { chain_id: 1, address: [0x70; 20] }, 100).expect("opens")
}

#[test]
fn a_tree_the_pool_holds_passes_and_each_question_is_named() {
    let s = session();
    let root = s.parts().1.tree().root();
    let (root_of, count_of) = (selector("root(uint256)"), selector("count()"));
    let mut node = fake(|_, data| {
        let call = data.trim_start_matches("0x");
        match call.get(..8) {
            Some(sel) if sel == root_of && call.ends_with(&"0".repeat(64)) => word_text(&root),
            Some(sel) if sel == count_of && call.len() == 8 => word_text(&count(0)),
            _ => String::from("\"0x\""),
        }
    });
    assert_eq!(held(&mut node, &s), Ok(()));
    let calls: Vec<&str> = node.asked.iter().map(|(m, _)| m.as_str()).collect();
    assert_eq!(calls, ["eth_call", "eth_call"]);
}

#[test]
fn another_root_or_another_count_is_refused() {
    let s = session();
    let root = s.parts().1.tree().root();
    let mut other = root;
    other[31] ^= 1;
    let count_of = selector("count()");
    let mut hidden = fake(|_, _| word_text(&other));
    assert_eq!(held(&mut hidden, &s), Err(String::from(HIDDEN)));
    assert_eq!(hidden.asked.len(), 1, "nothing more is asked");
    let mut moved = fake(|_, data| match data.trim_start_matches("0x") == count_of {
        true => word_text(&count(1)),
        false => word_text(&root),
    });
    assert_eq!(held(&mut moved, &s), Err(String::from(MOVED)));
    let mut cut = fake(|_, _| String::from("\"0x12\""));
    assert_eq!(held(&mut cut, &s), Err(String::from(HIDDEN)));
}

#[test]
fn a_tree_the_chain_moved_from_is_forgotten_and_read_again() {
    let (mut alice, bob) = (open(ALICE), open(BOB));
    let mut before = World::default();
    before.pays(6, &alice, 5);
    before.pays(6, &bob, 9);
    before.settled();
    alice.sync(&mut before, &|_, _| {}).expect("reads");
    assert_eq!(held_or_forget(&mut before, &mut alice), Ok(()));
    // The same two payments in the other order, and a block more.
    let mut after = World::default();
    after.pays(6, &bob, 9);
    after.pays(6, &alice, 5);
    after.pays(7, &bob, 1);
    after.settled();
    alice.sync(&mut after, &|_, _| {}).expect("reads on");
    assert_eq!(held(&mut after, &alice), Err(String::from(HIDDEN)), "reading on cannot mend it");
    assert_eq!(held_or_forget(&mut after, &mut alice), Err(String::from(HIDDEN)));
    assert_eq!(alice.read_to(), 5, "the next read starts at the deployment");
    alice.sync(&mut after, &|_, _| {}).expect("reads again");
    assert_eq!(held_or_forget(&mut after, &mut alice), Ok(()));
}

#[test]
fn the_queue_asked_is_the_oldest_waiting_of_every_wallet() {
    let waiting: Vec<u64> = (7..7 + 100).collect();
    assert_eq!(asked(&waiting), &waiting[..QUEUED]);
    assert_eq!(asked(&waiting).first(), Some(&7));
    assert_eq!(asked(&[3, 9]), &[3, 9]);
    assert!(asked(&[]).is_empty());
}
