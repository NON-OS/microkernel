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

//! What the shield service sends for the wallet: named by its own ids and
//! written down first, then each row told what became of it, one by one.

use shield_wire::{hex, SignedTx, SignedWhat, Values, OP_CONFIRM, OP_SHIELD_FROM_FRESH};
use wallet_screen_proofs::wallet::chain;
use wallet_screen_proofs::wallet::history::{UNLISTED, UNWRITTEN};
use wallet_screen_proofs::wallet::screen::side::activity_rows::{fate, what};
use wallet_screen_proofs::wallet::shield::fresh_move::Moving;
use wallet_screen_proofs::wallet::shield::signed_first::{answered, left, noted, Confirming};
use wallet_screen_proofs::wallet::state::State;

use crate::side_states::public_home;

const LANDED: [u8; 20] = [0x71; 20];

fn tx(n: u8, what: SignedWhat, coin: &str) -> SignedTx {
    SignedTx {
        hash: [n; 32],
        chain: 11_155_111,
        nonce: n.into(),
        to: [0x90; 20],
        fee_cap: 700,
        value: 0,
        what,
        coin: coin.into(),
        amount: 5_000_000_000_000_000_000,
    }
}

fn body(from: &[u8; 20], txs: &[SignedTx]) -> String {
    let mut v = Values::new();
    v.put("from", &hex(from));
    txs.iter().for_each(|t| {
        v.put("signed", &t.line());
    });
    v.text().into()
}

fn sent(n: &[u8]) -> String {
    let mut v = Values::new();
    n.iter().for_each(|n| {
        v.put("tx", &hex(&[*n; 32]));
    });
    v.text().into()
}

fn signing(landed: Option<[u8; 20]>, saved: bool) -> State {
    let mut s = public_home();
    s.vault.saved = saved;
    s.shield_ui.confirming = Some(Confirming::new("6".into(), landed));
    s.meter.landed.moving = landed.map(|address| Moving { address, ..Moving::default() });
    s
}

fn lines(s: &State) -> Vec<String> {
    let rows = s.broadcast.sent.list.iter();
    rows.map(|r| format!("{}: {}", what(&r.did), fate(r))).collect()
}

pub fn the_service_sends_what_was_written_down() {
    chain::pick(true);
    of_the_account();
    of_a_landed_address();
    not_as_asked();
    not_written();
    chain::pick(false);
}

fn of_the_account() {
    for (was, says) in [
        (tx(1, SignedWhat::Approval, "NOX"), "Approval for the pool to take 5 NOX"),
        (tx(1, SignedWhat::Deposit, "ETH"), "Deposit of 5 ETH"),
        (tx(1, SignedWhat::Settle, "ETH"), "Settlement of a private payment"),
    ] {
        let begun = || {
            let mut s = signing(None, false);
            let me = s.acct.address;
            assert!(noted(&mut s, &body(&me, std::slice::from_ref(&was))));
            assert_eq!(lines(&s), [format!("{says}: Sending")], "written before it goes");
            assert_eq!(
                s.broadcast.sent.next_nonce(was.chain, &me, 1),
                Some(2),
                "its nonce is held"
            );
            s
        };
        let mut s = begun();
        answered(&mut s, OP_CONFIRM, Some(&sent(&[1])));
        assert_eq!(lines(&s), [format!("{says}: Sent, not in a block yet")]);
        /* It failed, or the wallet locked meanwhile: only the chain knows. */
        let mut s = begun();
        answered(&mut s, OP_CONFIRM, None);
        assert_eq!(lines(&s), [format!("{says}: Not known yet")]);
        let mut s = begun();
        left(&mut s);
        assert_eq!(lines(&s), [format!("{says}: Not known yet")]);
    }
}

fn of_a_landed_address() {
    let mut s = signing(Some(LANDED), false);
    let all = [4, 5, 6].map(|n| tx(n, SignedWhat::Deposit, "NOX"));
    assert!(noted(&mut s, &body(&LANDED, &all)));
    let row = *s.broadcast.sent.get(&[4; 32]).expect("a row");
    assert_eq!((row.signer, row.from, row.token), (Some(LANDED), s.acct.address, None));
    answered(&mut s, OP_SHIELD_FROM_FRESH, Some(&sent(&[4])));
    let ends = ["Sent, not in a block yet", "Not known yet", "Not sent: nothing was paid"];
    assert_eq!(lines(&s), ends.map(|e| format!("Deposit of 5 NOX: {e}")), "the second broke off");
}

fn not_as_asked() {
    let one = [tx(1, SignedWhat::Deposit, "NOX")];
    let me = public_home().acct.address;
    let elsewhere = [SignedTx { chain: 1, ..one[0].clone() }];
    for bad in [
        body(&LANDED, &one),
        body(&me, &[]),
        body(&me, &elsewhere),
        body(&me, &one).replace("deposit", "swap"),
        String::new(),
    ] {
        let mut s = signing(None, false);
        assert!(!noted(&mut s, &bad), "{bad}");
        assert!(s.broadcast.sent.list.is_empty() && s.shield_ui.failure.is_some());
        assert!(s.shield_ui.confirming.is_none(), "nothing is confirmed");
    }
}

fn not_written() {
    let one = [tx(1, SignedWhat::Deposit, "NOX")];
    let mut s = signing(None, true);
    let me = s.acct.address;
    assert!(!noted(&mut s, &body(&me, &one)));
    assert_eq!((s.failure, s.broadcast.sent.list.len()), (Some(UNWRITTEN), 0));
    s.shield_ui.confirming = Some(Confirming::new("6".into(), None));
    assert!(noted(&mut s, &body(&me, &one)), "told, and signed again");
    let mut s = signing(Some(LANDED), true);
    assert!(!noted(&mut s, &body(&LANDED, &one)));
    let m = s.meter.landed.moving.as_ref().expect("the row under review");
    assert_eq!(m.stopped.as_deref(), Some(UNWRITTEN));
    assert!(s.failure.is_none() && UNLISTED.1.contains("not in Activity"));
}
