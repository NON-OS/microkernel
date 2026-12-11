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

//! The body of a NEVL v1 `wallet` record (the City abi/event_log.md,
//! kind 0x0601), the record NOX writes for each work-contract event a machine is
//! party to (nox/package/contracts/spec/JURY-EVIDENCE.md). NEVL is
//! little-endian, unlike the contracts' words.

use alloc::vec::Vec;

pub const WALLET_KIND: u16 = 0x0601;
/// The longest text field NEVL admits.
pub const MAX_MEMO: usize = 1024;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum WalletOp {
    Earned = 0,
    Spent = 1,
    Escrowed = 2,
    Released = 3,
    Slashed = 4,
}

/// op u8 | amount u128 | counterparty [32] | receipt [32] | memo text, or
/// None for a memo NEVL would refuse.
pub fn wallet_body(
    op: WalletOp,
    amount: u128,
    counterparty: &[u8; 32],
    receipt: &[u8; 32],
    memo: &str,
) -> Option<Vec<u8>> {
    let len = u16::try_from(memo.len()).ok().filter(|n| usize::from(*n) <= MAX_MEMO)?;
    let mut body = Vec::with_capacity(83 + memo.len());
    body.push(op as u8);
    body.extend_from_slice(&amount.to_le_bytes());
    body.extend_from_slice(counterparty);
    body.extend_from_slice(receipt);
    body.extend_from_slice(&len.to_le_bytes());
    body.extend_from_slice(memo.as_bytes());
    Some(body)
}
