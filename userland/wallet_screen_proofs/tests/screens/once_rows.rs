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

//! A dispute or a refund goes out from the order's once-only address: its
//! row stands before settle is given the bytes, the account's own nonce and
//! balance do not count it, and it is asked about by its own hash.

use shield_wire::FreshAsk;
use wallet_screen_proofs::wallet::history::UNWRITTEN;
use wallet_screen_proofs::wallet::order::escrow_sign::{answered, taken};
use wallet_screen_proofs::wallet::order::escrowing::Escrowing;
use wallet_screen_proofs::wallet::order::send_step::{SendStep, DISPUTE, REFUND};
use wallet_screen_proofs::wallet::screen::side::activity_rows::{fate, signer, what};
use wallet_screen_proofs::wallet::send::sent::{Reading, DROP_MS};
use wallet_screen_proofs::wallet::state::State;

use crate::side_states::public_home;

const CHAIN: u64 = 11_155_111;
const ONCE: [u8; 20] = [0x44; 20];
const HASH: [u8; 32] = [0xAB; 32];

/// An order whose `kind` is being signed by its refund address.
fn signing(kind: u8, saved: bool) -> State {
    let mut s = public_home();
    s.vault.saved = saved;
    s.meter.purchase = Some(crate::purchase::funding());
    again(&mut s, kind);
    s
}

fn again(s: &mut State, kind: u8) {
    let mut e = Escrowing::new(kind);
    e.step = SendStep::Signing(FreshAsk {
        address: ONCE,
        chain_id: CHAIN,
        nonce: 3,
        gas: 100,
        max_fee: 7,
        max_priority: 1,
        to: [0xE5; 20],
        value: 0,
        data: vec![1, 2, 3, 4],
    });
    s.meter.purchase.as_mut().expect("an order").escrow = Some(e);
}

fn step(s: &mut State) -> &mut SendStep {
    &mut s.meter.purchase.as_mut().and_then(|p| p.escrow.as_mut()).expect("under way").step
}

fn signed() -> Option<(Vec<u8>, [u8; 32])> {
    Some((vec![2, 9, 9], HASH))
}

#[test]
fn a_dispute_or_a_refund_has_its_row_before_it_goes() {
    for (kind, words) in [(DISPUTE, "Dispute of an order"), (REFUND, "Refund of an order")] {
        let mut s = signing(kind, false);
        taken(&mut s, signed());
        assert_eq!(*step(&mut s), SendStep::Broadcasting(vec![2, 9, 9]));
        let row = *s.broadcast.sent.get(&HASH).expect("a row");
        assert_eq!((what(&row.did).as_str(), fate(&row).as_str()), (words, "Sending"));
        assert_eq!(
            (row.chain, row.nonce, row.did.fee_cap, row.signer),
            (CHAIN, 3, 700, Some(ONCE))
        );
        assert!(signer(&row).expect("who").contains("an address used once"));
        /* Settle took it, or did not say so. */
        *step(&mut s) = SendStep::Failed("no answer");
        answered(&mut s);
        assert_eq!(fate(s.broadcast.sent.get(&HASH).expect("a row")), "Not known yet");
        *step(&mut s) = SendStep::Sent(HASH);
        answered(&mut s);
        assert_eq!(fate(s.broadcast.sent.get(&HASH).expect("a row")), "Sent, not in a block yet");
    }
}

#[test]
fn it_goes_only_once_its_row_is_written_or_the_person_was_told() {
    let mut s = signing(REFUND, true);
    taken(&mut s, signed());
    assert_eq!(*step(&mut s), SendStep::Failed(UNWRITTEN), "no disk answers here");
    assert!(s.broadcast.sent.list.is_empty() && s.history.told.is_some());
    again(&mut s, DISPUTE);
    taken(&mut s, signed());
    assert_eq!(*step(&mut s), SendStep::Failed(UNWRITTEN), "another one is told afresh");
    again(&mut s, DISPUTE);
    taken(&mut s, signed());
    assert!(matches!(step(&mut s), SendStep::Broadcasting(_)));
    /* Nothing signed, nothing noted. */
    let mut s = signing(REFUND, false);
    taken(&mut s, None);
    assert!(matches!(step(&mut s), SendStep::Failed(_)) && s.broadcast.sent.list.is_empty());
}

#[test]
fn the_account_does_not_count_what_a_once_only_address_sent() {
    let mut s = signing(DISPUTE, false);
    taken(&mut s, signed());
    let (l, me) = (&mut s.broadcast.sent, s.acct.address);
    assert_eq!(l.next_nonce(CHAIN, &me, 0), Some(0));
    assert_eq!(l.held(CHAIN, &me, 0), (0, 0));
    assert!(l.open(CHAIN, &me).is_empty() && !l.unknown_waiting(CHAIN, &me, 0, i64::MAX));
    /* Asked about by itself, each such address in turn. */
    let other = [0x45; 20];
    let mut second = *l.get(&HASH).expect("a row");
    (second.signer, second.hash) = (Some(other), [1; 32]);
    l.record(second);
    assert_eq!(l.open_once(CHAIN, &me, [0; 20]), Some((ONCE, vec![HASH])));
    assert_eq!(l.open_once(CHAIN, &me, ONCE), Some((other, vec![[1; 32]])));
    assert_eq!(l.open_once(CHAIN, &me, other), Some((ONCE, vec![HASH])));
    assert_eq!(l.open_once(1, &me, ONCE), None, "another network");
    /* Judged on its own nonce, by two hosts. */
    for host in ["one", "two"] {
        let none = Reading { receipt: None, head: 9, latest: 3, pending: 3, host };
        assert_eq!(l.doubted_of(&[HASH]), (host == "two").then_some("one"));
        l.judge(&HASH, none, i64::MAX / 2 + DROP_MS);
    }
    assert_eq!(l.open_once(CHAIN, &me, other), Some((other, vec![[1; 32]])));
}
