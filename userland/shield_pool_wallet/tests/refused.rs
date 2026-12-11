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

//! Every reply that is not the history of the pool stops the read, and a
//! node that returns fewer logs than the pool counts is not believed.

mod support;

use shield_pool_wallet::{Session, Stop};
use shielded_pool_core::note::ETH;
use shielded_pool_core::transfer::Action;
use support::world::{held, open, paid_pool, pays, settles, ALICE, HERE, TOKEN};
use support::Node;

#[test]
fn a_history_with_a_payment_missing_or_a_log_of_another_address_is_refused() {
    let (mut node, mut alice, _) = paid_pool();
    node.logs.remove(1);
    assert_eq!(alice.sync(&mut node, &|_, _| {}).unwrap_err(), Stop::History);
    let (mut node, mut alice, _) = paid_pool();
    node.logs[0].address = [0x71; 20];
    assert_eq!(alice.sync(&mut node, &|_, _| {}).unwrap_err(), Stop::Reply);
    let (mut node, mut alice, _) = paid_pool();
    node.logs[2].data.truncate(64);
    assert!(matches!(alice.sync(&mut node, &|_, _| {}).unwrap_err(), Stop::Log(_)));
    assert_eq!(Session::open("not recovery words", HERE, 0).err(), Some(Stop::Keys));
}

#[test]
fn a_node_that_drops_the_newest_logs_is_refused_and_another_node_reads_it_all() {
    for dropped in [(0, 1), (1, 0)] {
        let (mut node, mut alice, _) = paid_pool();
        node.dropped = dropped;
        assert_eq!(alice.sync(&mut node, &|_, _| {}).unwrap_err(), Stop::History);
        assert_eq!(alice.held(), []);
        node.dropped = (0, 0);
        assert_eq!(alice.sync(&mut node, &|_, _| {}).unwrap().events, 4);
        assert_eq!(alice.held(), [held(ETH, 0, 12, 2), held(TOKEN, 0, 9, 1)]);
    }
}

#[test]
fn a_record_that_does_not_give_the_root_it_names_is_refused() {
    let (mut node, mut alice, _) = paid_pool();
    alice.sync(&mut node, &|_, _| {}).unwrap();
    settles(&mut node, 12_001, &alice, ETH, Action::Insert);
    // One bit of the new root, bytes 8..40 of the record, after two offsets and a length.
    node.logs[4].data[3 * 32 + 8] ^= 1;
    assert_eq!(alice.sync(&mut node, &|_, _| {}).unwrap_err(), Stop::History);
    assert_eq!(alice.held(), []);
}

/// A node whose chain grows by one payment while the first read runs.
type Grow = Box<dyn FnOnce(&mut Node)>;
struct Growing(Node, Option<Grow>);

impl shield_pool_wallet::Chain for Growing {
    fn ask(&mut self, body: &[u8]) -> Result<Vec<u8>, String> {
        let reply = self.0.ask(body);
        if self.0.asked.len() == 3 {
            if let Some(grow) = self.1.take() {
                grow(&mut self.0);
            }
        }
        reply
    }
}

#[test]
fn a_chain_that_grows_while_it_is_read_is_read_to_its_new_head() {
    let (mut node, mut alice) = (Node::default(), open(ALICE));
    let to = open(ALICE);
    pays(&mut node, 10, 0, &alice, ETH, 5);
    let grow = move |n: &mut Node| pays(n, 11, 1, &to, ETH, 2);
    let mut chain = Growing(node, Some(Box::new(grow)));
    let read = alice.sync(&mut chain, &|_, _| {}).unwrap();
    assert_eq!((read.head, read.events), (11, 2));
    assert_eq!(alice.held(), [held(ETH, 0, 7, 2)]);
}
