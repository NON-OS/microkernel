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

//! What the review of a private payment or a withdrawal says before the
//! person signs: the amount and who receives it, the account that signs
//! and pays the fee, the pool contract, the gas limit, and the most that
//! account can pay for it. Pure, so the wallet proofs run it on the host.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

/// A private payment to a nox1 address, or a withdrawal to an account.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Spend {
    Pay,
    Withdraw,
}

/// What was asked and the call under review, as text where it is shown.
pub struct Asked<'a> {
    pub spend: Spend,
    /// The amount with its asset, as typed and read back.
    pub amount: &'a str,
    /// The nox1 address paid, or the account a withdrawal pays.
    pub to: &'a str,
    /// The account that signs, sends and pays the fee.
    pub from: &'a str,
    /// The pool contract the call goes to.
    pub contract: &'a str,
    pub gas: u64,
    pub value_wei: u128,
    pub fee_cap_wei: u128,
}

/// The asset of `all` whose contract is `contract`, so an amount is named in
/// the asset it was asked in.
pub fn asset_of(contract: &[u8; 20], all: &[(u8, [u8; 20])]) -> Option<u8> {
    all.iter().find(|(_, c)| c == contract).map(|(a, _)| *a)
}

/// A nox1 address cut to its start and end, so it fits one row.
pub fn short(to: &str) -> String {
    match (to.get(..9), to.len() > 22) {
        (Some(head), true) => format!("{head}…{}", &to[to.len() - 8..]),
        _ => String::from(to),
    }
}

/// The rows, in order: label, then text. `eth` writes wei as ETH.
pub fn facts(a: &Asked, eth: fn(u128) -> String) -> Vec<(&'static str, String)> {
    let (paid, to) = match a.spend {
        Spend::Pay => ("pays privately", short(a.to)),
        Spend::Withdraw => ("withdraws", String::from(a.to)),
    };
    let total = a.value_wei.saturating_add(a.fee_cap_wei);
    alloc::vec![
        (paid, String::from(a.amount)),
        ("to", to),
        ("from", String::from(a.from)),
        ("contract", String::from(a.contract)),
        ("gas limit", format!("{}", a.gas)),
        ("network fee, at most", format!("{} ETH", eth(a.fee_cap_wei))),
        ("this account pays, at most", format!("{} ETH", eth(total))),
    ]
}
