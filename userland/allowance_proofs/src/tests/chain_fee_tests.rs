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

//! A payment is signed with its chain and its fees, not only its recipient
//! and amount: an allowance for one chain is refused on any other, and one
//! whose gas times max fee per gas passes the ceiling of the owner, or does not
//! fit at all, is refused, and nothing refused is counted.

use nonos_allowance::{Allowance, Ask, Refusal, Table};

const AGENT: [u8; 32] = [1; 32];
const SHOP: [u8; 20] = [0xA1; 20];
const SEPOLIA: u64 = 11_155_111;
const MAINNET: u64 = 1;
const FEES: u128 = 3_000_000_000_000_000;

fn table() -> Table {
    let mut t = Table::default();
    let a = Allowance {
        agent: AGENT,
        key: 7,
        owner_pid: 40,
        chain: SEPOLIA,
        max_fee: FEES,
        limit: 100,
        spent: 0,
        fees: 0,
        expires: u64::MAX,
        recipients: vec![SHOP],
    };
    t.allow(a, 0).unwrap_or_else(|r| panic!("{r:?}"));
    t
}

/// A 256-bit big-endian word holding `v`.
fn word(v: u128) -> [u8; 32] {
    let mut w = [0; 32];
    w[16..].copy_from_slice(&v.to_be_bytes());
    w
}

fn tx(chain: u64, gas: [u8; 32], max_fee: [u8; 32]) -> Ask {
    Ask::of_tx((SHOP, 10), chain.to_be_bytes(), (&gas, &max_fee, &word(0)))
}

#[test]
fn an_allowance_for_one_chain_is_refused_on_another() {
    let t = table();
    let gwei = 1_000_000_000;
    assert!(t.check(&AGENT, &tx(SEPOLIA, word(65_000), word(30 * gwei)), 0).is_ok());
    assert_eq!(
        t.check(&AGENT, &tx(MAINNET, word(65_000), word(30 * gwei)), 0).err(),
        Some(Refusal::Chain)
    );
}

#[test]
fn a_fee_past_the_ceiling_or_past_any_number_is_refused() {
    let t = table();
    // 65,000 gas at 46.16 gwei is just within 0.003; at 46.2 gwei, past it.
    assert!(t.check(&AGENT, &tx(SEPOLIA, word(65_000), word(46_153_846_153)), 0).is_ok());
    assert_eq!(
        t.check(&AGENT, &tx(SEPOLIA, word(65_000), word(46_200_000_000)), 0).err(),
        Some(Refusal::Fee)
    );
    let mut huge = [0; 32];
    huge[0] = 1;
    assert_eq!(t.check(&AGENT, &tx(SEPOLIA, word(1), huge), 0).err(), Some(Refusal::Fee));
    let (g, f) = (word(u128::MAX / 2), word(3));
    assert_eq!(t.check(&AGENT, &tx(SEPOLIA, g, f), 0).err(), Some(Refusal::Fee));
    assert_eq!(t.get(&AGENT).map(|a| a.spent), Some(0));
}

#[test]
fn every_refusal_reads_back_from_its_number() {
    for r in [Refusal::Chain, Refusal::Fee, Refusal::OverLimit, Refusal::Recipients] {
        assert_eq!(Refusal::from_code(r as u8), Some(r));
    }
}

#[test]
fn fees_are_counted_against_the_ceiling_in_all() {
    let mut t = table();
    let gwei = 1_000_000_000;
    // 65,000 gas at 20 gwei is 0.0013: two fit under 0.003, a third does not.
    let pay = tx(SEPOLIA, word(65_000), word(20 * gwei));
    for _ in 0..2 {
        assert!(t.check(&AGENT, &pay, 0).is_ok());
        t.charge(&AGENT, &pay);
    }
    assert_eq!(t.check(&AGENT, &pay, 0).err(), Some(Refusal::Fee));
    assert_eq!(t.get(&AGENT).map(|a| (a.spent, a.fees)), Some((20, 2_600_000_000_000_000)));
}

#[test]
fn a_payment_of_nothing_is_refused() {
    let t = table();
    let nothing = Ask::of_tx((SHOP, 0), SEPOLIA.to_be_bytes(), (&word(1), &word(1), &word(0)));
    assert_eq!(t.check(&AGENT, &nothing, 0).err(), Some(Refusal::Nothing));
}

#[test]
fn a_tip_above_the_max_fee_is_refused() {
    let t = table();
    let fees = (&word(21_000), &word(10), &word(11));
    let ask = Ask::of_tx((SHOP, 10), SEPOLIA.to_be_bytes(), fees);
    assert_eq!(t.check(&AGENT, &ask, 0).err(), Some(Refusal::Fee));
    let fees = (&word(21_000), &word(10), &word(10));
    assert!(t.check(&AGENT, &Ask::of_tx((SHOP, 10), SEPOLIA.to_be_bytes(), fees), 0).is_ok());
}
