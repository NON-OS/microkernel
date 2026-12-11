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
//! The fold at the town hall and the Agora: the treasury moves as the wallet
//! says, and the Agora counts each peer once.

use nonos_city::City;
use nonos_eventlog::*;

#[test]
fn the_treasury_and_the_agora_count_what_they_are_told() {
    let mut c = City::new();
    let w = |op, amount| {
        Event::Wallet(Wallet { op, amount, counterparty: [0; 32], receipt: [0; 32], memo: "" })
    };
    for (op, n) in [
        (WalletOp::Earned, 100),
        (WalletOp::Escrowed, 40),
        (WalletOp::Slashed, 15),
        (WalletOp::Released, 5),
    ] {
        c.apply_event(1, &w(op, n));
    }
    assert_eq!((c.hall.earned, c.hall.escrowed, c.hall.slashed), (100, 20, 15));
    let m = |peer| Event::Message(Message { inbound: true, peer, digest: [0; 32], text: "" });
    c.apply_event(2, &m([1; 32]));
    c.apply_event(3, &m([1; 32]));
    c.apply_event(4, &m([2; 32]));
    assert_eq!((c.agora.peers.len(), c.agora.messages_in), (2, 3));
}

#[test]
fn a_sealed_suite_waits_for_the_owner_until_approved_or_refused() {
    let mut c = City::new();
    let sealed = |n: u8, suite| Event::TestSealed(TestSealed { digest: [n; 32], suite });
    c.apply_event(1, &sealed(1, "wire"));
    c.apply_event(2, &sealed(2, "parser"));
    assert_eq!(c.hall.pending.len(), 2);
    let decide = |n: u8, approved| {
        Event::SealedApproval(SealedApproval { approved, digest: [n; 32], suite: "" })
    };
    c.apply_event(3, &decide(1, true));
    c.apply_event(4, &decide(2, false));
    c.apply_event(5, &decide(9, true));
    assert!(c.hall.pending.is_empty());
    assert_eq!(
        (c.hall.approvals, c.hall.rejections),
        (2, 1),
        "an approval of no pending suite still counts"
    );
}
