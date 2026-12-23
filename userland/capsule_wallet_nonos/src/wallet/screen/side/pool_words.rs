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

//! The words of the pool's three forms: each title, lead and receiver,
//! what anyone can see of it and what stays hidden, and its press.

use crate::wallet::state::shield_ui::{SHIELD_DEPOSIT, SHIELD_WITHDRAW};

pub struct Words {
    pub title: &'static str,
    pub lead: &'static str,
    /// The receiver field's hint and tag; None where the form has none.
    pub to: Option<(&'static str, &'static str)>,
    pub seen: &'static str,
    pub hidden: &'static str,
    pub press: &'static str,
    pub key: &'static str,
}

const SEND: Words = Words {
    title: "Send privately",
    lead: "A nox1 address is paid privately. For a 0x address, use the Ethereum side.",
    to: Some(("a nox1 address (Ctrl+V pastes)", "Private payment")),
    seen: "The Private side's own 0x account sent a pool transfer and paid its fee. Every \
        private payment sent from here leaves from that account, so they can be linked to \
        each other. The account the Ethereum side shows is not in them.",
    hidden: "Who was paid, and how much.",
    press: "Prove payment",
    key: "Prove",
};

const DEPOSIT: Words = Words {
    title: "Deposit",
    lead: "A deposit moves a public balance of this account into a note only this wallet \
        can open. The pool takes exactly the amount: no fee.",
    to: None,
    seen: "This 0x account paid the pool this amount, and its fee. A deposit is public.",
    hidden: "Where the note goes once it is in the pool, and when it is spent.",
    press: "Review deposit",
    key: "Review",
};

const WITHDRAW: Words = Words {
    title: "Withdraw",
    lead: "A withdrawal pays an Ethereum account out of the pool. Withdraw to a fresh \
        account, never to the one that deposited.",
    to: Some(("0x and 40 hex digits; empty pays the Ethereum side's account", "Public payment")),
    seen: "The receiving account and the amount, and that the Private side's own 0x account \
        sent the call.",
    hidden: "Which notes paid for it, and where they came from.",
    press: "Prove withdrawal",
    key: "Prove",
};

/// The words of the form on `screen`: a payment's unless a deposit or a
/// withdrawal.
pub fn words(screen: u8) -> &'static Words {
    match screen {
        SHIELD_DEPOSIT => &DEPOSIT,
        SHIELD_WITHDRAW => &WITHDRAW,
        _ => &SEND,
    }
}
