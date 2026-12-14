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
//! The settle call the shield service answers for a spend, checked before
//! it is shown or signed. The proof hides whom a private payment pays, but
//! what leaves the pool is public in the record: the wallet reads it from
//! the call and refuses a call that pays out anything it did not ask for,
//! or that names another account than its own as the payee, or that pays
//! a relay or a tip: this wallet sends its own settle, so it pays neither.
//! Pure.

use super::pool_plan::CallHead;

pub const NOT_THE_SPEND: &str =
    "The shield answered a call that is not this spend, so nothing was signed.";

/// `settle(bytes,bytes,address,uint256[])`.
pub const SETTLE: [u8; 4] = [0x1d, 0x52, 0x1d, 0x84];
/// The record of a transfer: 272 bytes of header and 1,234 of notes.
pub const RECORD: usize = 1_506;
/// Where the record starts in the call: selector, four head words, length.
const AT: usize = 4 + 4 * 32 + 32;
/// Header fields of the record, by offset: relay, tip, asset, in, out, who.
const RELAY: usize = 200;
const ASSET: usize = 216;
const AMOUNT_IN: usize = 236;
const AMOUNT_OUT: usize = 244;
const WHO: usize = 252;

/// What the wallet asked for. A private payment or an insert pays nothing
/// out; a withdrawal pays `units` to `receiver`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Asked {
    pub asset: [u8; 20],
    /// Units paid out of the pool: zero unless this is a withdrawal.
    pub out: u64,
    /// Who is paid out; ignored when `out` is zero.
    pub receiver: [u8; 20],
    /// The account that sends the call and is its payee.
    pub own: [u8; 20],
}

fn word(data: &[u8], i: usize) -> Option<&[u8]> {
    data.get(4 + 32 * i..36 + 32 * i)
}

fn is(word: Option<&[u8]>, tail: &[u8]) -> bool {
    word.is_some_and(|w| w.ends_with(tail) && w[..32 - tail.len()].iter().all(|b| *b == 0))
}

/// Whether `data` is a settle of exactly what was asked, its relay and tip
/// (bytes 200..216 of the record) zero.
pub fn spend_ok(data: &[u8], asked: &Asked) -> bool {
    let Some(record) = data.get(AT..AT + RECORD) else { return false };
    let u64_at =
        |at: usize| record.get(at..at + 8).and_then(|b| b.try_into().ok()).map(u64::from_be_bytes);
    let (amount_in, amount_out) = (u64_at(AMOUNT_IN), u64_at(AMOUNT_OUT));
    data.starts_with(&SETTLE)
        && is(word(data, 0), &[0x80])
        && is(word(data, 2), &asked.own)
        && is(word(data, 4), &(RECORD as u16).to_be_bytes())
        && record.get(RELAY..ASSET).is_some_and(|fees| fees.iter().all(|b| *b == 0))
        && record.get(ASSET..ASSET + 20) == Some(&asked.asset[..])
        && amount_in == Some(0)
        && amount_out == Some(asked.out)
        && (asked.out == 0 || record.get(WHO..WHO + 20) == Some(&asked.receiver[..]))
}

/// A spend is settled by one call, to the pool, that carries no wei.
pub fn settle_only(calls: &[CallHead], pool: &[u8; 20]) -> Result<(), &'static str> {
    let ok = matches!(calls, [call] if call.to == *pool && call.wei == 0);
    ok.then_some(()).ok_or(NOT_THE_SPEND)
}
