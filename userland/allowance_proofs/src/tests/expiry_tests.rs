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

//! Allowances end: one that has expired pays nothing, a full table lets go
//! of the expired to take a new one, and the owner that set one, and only
//! that owner, may take it away.

use nonos_allowance::client::{allow, revoke};
use nonos_allowance::wire::{caller, parse_allow, parse_revoke, status, E_TIME};
use nonos_allowance::{Allowance, Ask, Refusal, Table};

const SHOP: [u8; 20] = [0xA1; 20];

fn allowance(agent: u8, expires: u64) -> Allowance {
    Allowance {
        agent: [agent; 32],
        key: 7,
        owner_pid: 40,
        chain: 1,
        max_fee: 10,
        limit: 100,
        spent: 0,
        fees: 0,
        expires,
        recipients: vec![SHOP],
    }
}

fn ask() -> Ask {
    Ask { recipient: SHOP, amount: 1, chain: 1, fee: Some(10) }
}

#[test]
fn an_expired_allowance_pays_nothing() {
    let mut t = Table::default();
    t.allow(allowance(1, 1_000), 0).unwrap_or_else(|r| panic!("{r:?}"));
    assert!(t.check(&[1; 32], &ask(), 999).is_ok());
    assert_eq!(t.check(&[1; 32], &ask(), 1_000).err(), Some(Refusal::Expired));
    assert_eq!(status(Refusal::Expired), E_TIME);
}

#[test]
fn a_full_table_lets_go_of_the_expired_and_only_them() {
    let mut t = Table::default();
    for a in 0..32u8 {
        let expires = if a < 3 { 500 } else { u64::MAX };
        t.allow(allowance(a, expires), 0).unwrap_or_else(|r| panic!("{r:?}"));
    }
    assert_eq!(t.allow(allowance(100, u64::MAX), 499), Err(Refusal::Full));
    assert_eq!(t.allow(allowance(100, u64::MAX), 500), Ok(()));
    assert!(t.get(&[0; 32]).is_none() && t.get(&[3; 32]).is_some());
    // Three let go, three taken: then the table is full again.
    assert!(t.allow(allowance(101, u64::MAX), 500).is_ok());
    assert!(t.allow(allowance(102, u64::MAX), 500).is_ok());
    assert_eq!(t.allow(allowance(103, u64::MAX), 500), Err(Refusal::Full));
}

#[test]
fn only_the_owner_revokes_and_a_revoked_agent_pays_nothing() {
    let mut t = Table::default();
    t.allow(allowance(1, u64::MAX), 0).unwrap_or_else(|r| panic!("{r:?}"));
    assert_eq!(t.revoke(&[1; 32], 41), Err(Refusal::NoAllowance));
    assert!(t.check(&[1; 32], &ask(), 0).is_ok());
    assert_eq!(t.revoke(&[1; 32], 40), Ok(()));
    assert_eq!(t.check(&[1; 32], &ask(), 0).err(), Some(Refusal::NoAllowance));
    assert_eq!(t.revoke(&[1; 32], 40), Err(Refusal::NoAllowance));
}

#[test]
fn allow_and_revoke_frames_read_back() {
    let a = allowance(1, 0);
    let frame = allow(40, &a, 2_000);
    let body = caller(&frame).map(|(_, b)| b).unwrap_or_default();
    let read = parse_allow(body, 40, 10_000).unwrap_or_else(|| panic!("not read"));
    assert_eq!(read.expires, 12_000);
    let far = parse_allow(body, 40, u64::MAX - 1).unwrap_or_else(|| panic!("not read"));
    assert_eq!(far.expires, u64::MAX, "a lifetime past the end of time is held there");
    let frame = revoke(40, &[9; 32]);
    assert_eq!(caller(&frame).and_then(|(_, b)| parse_revoke(b)), Some([9; 32]));
    assert_eq!(parse_revoke(&[9; 31]), None);
}
