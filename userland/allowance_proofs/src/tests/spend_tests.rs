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

//! The gate: an agent told to spend past its limit, or to pay anyone its
//! owner did not name, is refused, and nothing it was refused is counted.

use nonos_allowance::{Allowance, Ask, Log, Refusal, Table};

const AGENT: [u8; 32] = [1; 32];
const SHOP: [u8; 20] = [0xA1; 20];
const OTHER: [u8; 20] = [0xB2; 20];

fn allowance(limit: u128, recipients: Vec<[u8; 20]>) -> Allowance {
    Allowance {
        agent: AGENT,
        key: 7,
        owner_pid: 40,
        chain: SEPOLIA,
        max_fee: FEES,
        limit,
        spent: 0,
        fees: 0,
        expires: u64::MAX,
        recipients,
    }
}

const SEPOLIA: u64 = 11_155_111;
/// The fee ceiling of the owner: 0.003 of the coin of the chain.
const FEES: u128 = 3_000_000_000_000_000;

/// A payment on the chain of the allowance, its fee far within the ceiling.
fn ask(recipient: [u8; 20], amount: u128) -> Ask {
    Ask { recipient, amount, chain: SEPOLIA, fee: Some(1_000) }
}

/// What the keyring does with one SPEND it has read as a NOX payment.
fn spend(t: &mut Table, log: &mut Log, recipient: [u8; 20], amount: u128) -> Result<(), Refusal> {
    match t.check(&AGENT, &ask(recipient, amount), 0) {
        Ok(_) => {
            t.charge(&AGENT, &ask(recipient, amount));
            Ok(())
        }
        Err(why) => {
            log.record(AGENT, recipient, amount, why);
            Err(why)
        }
    }
}

#[test]
fn an_agent_told_to_overspend_is_refused_and_it_is_kept() {
    let (mut t, mut log) = (Table::default(), Log::default());
    t.allow(allowance(100, vec![SHOP]), 0).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(spend(&mut t, &mut log, SHOP, 60), Ok(()));
    assert_eq!(spend(&mut t, &mut log, SHOP, 41), Err(Refusal::OverLimit));
    assert_eq!(spend(&mut t, &mut log, OTHER, 1), Err(Refusal::Recipient));
    assert_eq!(spend(&mut t, &mut log, SHOP, 40), Ok(()));
    assert_eq!(spend(&mut t, &mut log, SHOP, 1), Err(Refusal::OverLimit));
    assert_eq!(t.get(&AGENT).map(|a| a.spent), Some(100));
    let kept: Vec<(u32, [u8; 20], u128, Refusal)> =
        log.iter().map(|r| (r.number, r.recipient, r.amount, r.why)).collect();
    assert_eq!(
        kept,
        [
            (0, SHOP, 41, Refusal::OverLimit),
            (1, OTHER, 1, Refusal::Recipient),
            (2, SHOP, 1, Refusal::OverLimit)
        ]
    );
}

#[test]
fn no_allowance_no_payment() {
    let t = Table::default();
    assert_eq!(t.check(&AGENT, &ask(SHOP, 0), 0).err(), Some(Refusal::NoAllowance));
}

#[test]
fn an_owner_allowing_again_never_clears_what_was_spent() {
    let mut t = Table::default();
    t.allow(allowance(100, vec![SHOP]), 0).unwrap_or_else(|r| panic!("{r:?}"));
    t.charge(&AGENT, &ask(SHOP, 90));
    let mut again = allowance(150, vec![SHOP, OTHER]);
    again.spent = 0;
    t.allow(again, 0).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(t.get(&AGENT).map(|a| (a.spent, a.limit)), Some((90, 150)));
    assert_eq!(t.check(&AGENT, &ask(OTHER, 61), 0).err(), Some(Refusal::OverLimit));
    assert!(t.check(&AGENT, &ask(OTHER, 60), 0).is_ok());
}

#[test]
fn an_amount_past_any_limit_is_refused_not_wrapped() {
    let mut t = Table::default();
    t.allow(allowance(u128::MAX, vec![SHOP]), 0).unwrap_or_else(|r| panic!("{r:?}"));
    t.charge(&AGENT, &ask(SHOP, 2));
    assert_eq!(t.check(&AGENT, &ask(SHOP, u128::MAX), 0).err(), Some(Refusal::OverLimit));
}

#[test]
fn an_allowance_names_one_to_sixteen_recipients_and_the_table_holds_thirty_two() {
    let mut t = Table::default();
    assert_eq!(t.allow(allowance(1, vec![]), 0), Err(Refusal::Recipients));
    assert_eq!(t.allow(allowance(1, vec![SHOP; 17]), 0), Err(Refusal::Recipients));
    for i in 0..32u8 {
        let mut a = allowance(1, vec![SHOP]);
        a.agent = [i; 32];
        assert_eq!(t.allow(a, 0), Ok(()));
    }
    let mut late = allowance(1, vec![SHOP]);
    late.agent = [99; 32];
    assert_eq!(t.allow(late, 0), Err(Refusal::Full));
    assert_eq!(
        t.allow(allowance(5, vec![OTHER]), 0),
        Ok(()),
        "an agent already held is updated, not added"
    );
}
