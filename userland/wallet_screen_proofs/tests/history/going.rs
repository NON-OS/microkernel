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

//! A payment stopped at each point between its signature and the node's
//! answer: from the moment a byte may leave, the disk holds its row, and
//! the next start asks the chain about it rather than lose it.

use wallet_screen_proofs::wallet::act::{broadcast, Purpose};
use wallet_screen_proofs::wallet::history::book::put;
use wallet_screen_proofs::wallet::history::file::Rows;
use wallet_screen_proofs::wallet::history::going::{ended, UNWRITTEN};
use wallet_screen_proofs::wallet::screen::side::activity_rows::fate as said;
use wallet_screen_proofs::wallet::send::sent::{Ledger, Reading, Word, DROP_MS};
use wallet_screen_proofs::wallet::state::{new_state, record_tx, State};

use crate::{boot, sent, Act, Disk, Fate, KEY, ME};

const DAY: u64 = 1_800_000_100;
const HASH: [u8; 32] = [8; 32];

/// The points a payment can be cut at, in order.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug)]
enum Stop {
    Signed,
    Written,
    Sent,
    Answered,
    Noted,
}

fn write(d: &mut Disk, l: &Ledger) {
    let mut mark = d.mark;
    let rows = Rows { sent: l.list.iter().map(|s| (*s, false)).collect(), ..Rows::default() };
    put(d, &KEY, &ME, &mut mark, &rows);
}

/// The disk after a payment stopped at `stop`, the node saying `word`.
fn until(stop: Stop, word: Option<Word>) -> Disk {
    let (mut d, mut l) = (Disk::default(), Ledger::default());
    if stop >= Stop::Written {
        l.record(crate::Sent { word: Word::Sending, ..sent(8, Act::Pay, Fate::Waiting) });
        write(&mut d, &l);
    }
    if stop >= Stop::Answered {
        assert!(l.answered(&HASH, word));
    }
    if stop >= Stop::Noted {
        write(&mut d, &l);
    }
    d
}

/// The ledger after the next start.
fn next(d: &mut Disk) -> Ledger {
    let mut l = Ledger::default();
    l.restore(boot(d).1.expect("trusted").sent, 0, DAY);
    l
}

fn line(l: &Ledger) -> String {
    l.get(&HASH).map(said).unwrap_or_default()
}

fn reading(receipt: Option<(u64, bool)>, host: &'static str) -> Reading {
    Reading { receipt, head: 60, latest: 8, pending: 8, host }
}

#[test]
fn a_stop_at_any_point_leaves_no_payment_out_of_the_list() {
    let taken = Some(Word::Taken);
    assert!(next(&mut until(Stop::Signed, taken)).list.is_empty(), "nothing went");
    for stop in [Stop::Written, Stop::Sent, Stop::Answered] {
        let mut l = next(&mut until(stop, taken));
        assert_eq!(line(&l), "Not known yet", "{stop:?}");
        assert_eq!(l.open(1, &ME), [HASH], "looked up by its hash");
        assert_eq!(l.next_nonce(1, &ME, 8), Some(9), "its nonce is held meanwhile");
        l.judge(&HASH, reading(Some((55, true)), "one"), 0);
        assert_eq!(line(&l), "In block 55", "{stop:?}");
        /* No block and no node has it: said by two hosts, and only late. */
        let mut l = next(&mut until(stop, taken));
        assert_eq!(l.judge(&HASH, reading(None, "one"), 0), None);
        assert_eq!(line(&l), "Not known yet");
        for host in ["one", "two"] {
            l.judge(&HASH, reading(None, host), DROP_MS);
        }
        assert_eq!(line(&l), "Dropped: nothing was paid");
        assert_eq!(l.next_nonce(1, &ME, 8), Some(8));
    }
    assert_eq!(line(&next(&mut until(Stop::Noted, taken))), "Sent, not in a block yet");
    assert_eq!(line(&next(&mut until(Stop::Noted, Some(Word::Unknown)))), "Not known yet");
}

#[test]
fn a_payment_the_node_refused_is_said_and_frees_its_nonce() {
    let l = next(&mut until(Stop::Noted, None));
    assert_eq!(line(&l), "Not sent: nothing was paid");
    assert_eq!((l.next_nonce(1, &ME, 8), l.open(1, &ME).len()), (Some(8), 0));
    let mut l = Ledger::default();
    l.record(sent(8, Act::Pay, Fate::InBlock { block: 5, ok: true }));
    assert!(!l.answered(&HASH, None), "a block that holds it says more");
}

/// A signed payment of `amount`, ready to go.
fn signed(amount: u128, saved: bool) -> State {
    let mut s = new_state();
    s.acct.address = ME;
    s.vault.saved = saved;
    again(&mut s, amount);
    s
}

fn again(s: &mut State, amount: u128) {
    record_tx(s, b"send", &[2, 1, 1], HASH);
    let mut did = sent(8, Act::Pay, Fate::Waiting).did;
    did.amount = amount;
    s.tx.did = Some(did);
    s.tx.from = s.acct.address;
}

/* A call of the pool the settle account signed: its row, and the nonce it
 * holds, are that account's and not the open one's. */
#[test]
fn a_row_is_of_the_account_that_signed_it() {
    const SETTLE: [u8; 20] = [0x77; 20];
    let mut s = signed(5, false);
    s.tx.from = SETTLE;
    assert!(broadcast(&mut s, Purpose::Shield));
    let l = &s.broadcast.sent;
    assert_eq!((l.open(l.list[0].chain, &SETTLE), l.list[0].from), (vec![HASH], SETTLE));
    assert!(l.open(l.list[0].chain, &ME).is_empty());
}

#[test]
fn nothing_goes_out_before_its_row_is_written_unless_the_person_was_told() {
    /* No disk answers here, so a wallet that is saved cannot write. */
    let mut s = signed(5, true);
    assert!(!broadcast(&mut s, Purpose::Pay));
    assert!(s.action.is_none() && s.broadcast.sent.list.is_empty(), "nothing left");
    assert_eq!(s.failure, Some(UNWRITTEN));
    /* Another payment is told afresh; the same one, signed again, goes. */
    again(&mut s, 6);
    assert!(!broadcast(&mut s, Purpose::Pay) && s.action.is_none());
    again(&mut s, 6);
    assert!(broadcast(&mut s, Purpose::Pay) && s.action.is_some());
    assert_eq!(line(&s.broadcast.sent), "Sending");
    ended(&mut s, &HASH, Some(Word::Taken));
    assert_eq!(line(&s.broadcast.sent), "Sent, not in a block yet");
    /* A wallet in memory only has no disk to ask, and says nothing of one. */
    let mut s = signed(5, false);
    assert!(broadcast(&mut s, Purpose::Pay) && s.failure.is_none());
    assert_eq!(line(&s.broadcast.sent), "Sending");
}
