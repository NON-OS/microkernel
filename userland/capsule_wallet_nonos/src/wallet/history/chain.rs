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

//! Token payments read back from the chain: which blocks to ask for next,
//! the batch that asks, and its answer as rows. Only the network's own NOX
//! and USDC contracts are asked, so nobody else's token can put a row here,
//! and a transfer of nothing, which anyone can make in this account's name,
//! is left out. Pure.

use alloc::vec::Vec;

use nonos_eth_rpc::{
    object_for_id, parse_logs, parse_u64, request_batch, request_block_number, request_chain_id,
    request_transfers, Log,
};

use super::file::Span;
use super::seen::{dated, Seen, Way};

/// The most blocks one eth_getLogs asks for, and the fewest a node that
/// refuses is offered before it is given up on.
pub const PAGE_MOST: u64 = nonos_eth_rpc::LOG_PAGE_BLOCKS;
pub const PAGE_LEAST: u64 = 1_000;
/// Pages in one batch.
const PAGES: u64 = 4;
/// Blocks kept away from: under them nothing is reorganised away.
pub const SETTLED: u64 = crate::wallet::send::sent::CONFIRMATIONS;

const ID_CHAIN: u64 = 1;
const ID_HEAD: u64 = 2;
const ID_PAGE: u64 = 10;
/// keccak256 of Transfer(address,address,uint256).
pub const TRANSFER: [u8; 32] = [
    0xdd, 0xf2, 0x52, 0xad, 0x1b, 0xe2, 0xc8, 0x9b, 0x69, 0xc2, 0xb0, 0x68, 0xfc, 0x37, 0x8d, 0xaa,
    0x95, 0x2b, 0xa7, 0xf1, 0x63, 0xc4, 0xa1, 0x16, 0x28, 0xf5, 0x5a, 0x4d, 0xf5, 0x23, 0xb3, 0xef,
];

/// The blocks of one batch, and whether they are older than those read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Stretch {
    pub from: u64,
    pub to: u64,
    pub older: bool,
}

/// What to read next: first up to the newest settled block, on from what was
/// read, then back from the oldest. None at the first block there is.
pub fn next(read: Option<&Span>, head: u64, page: u64) -> Option<Stretch> {
    let top = head.checked_sub(SETTLED)?;
    let most = page.max(1) * PAGES - 1;
    match read {
        Some(r) if r.high < top => {
            let from = r.high + 1;
            Some(Stretch { from, to: top.min(from.saturating_add(most)), older: false })
        }
        Some(r) => {
            let to = r.low.checked_sub(1)?;
            Some(Stretch { from: to.saturating_sub(most), to, older: true })
        }
        None => Some(Stretch { from: top.saturating_sub(most), to: top, older: true }),
    }
}

/// `span` once `s` was read too; the first read makes it.
pub fn read_too(span: Option<&Span>, s: &Stretch, chain: u64, me: [u8; 20]) -> Span {
    let old = span.copied().unwrap_or(Span { chain, me, low: s.from, high: s.to });
    Span { low: old.low.min(s.from), high: old.high.max(s.to), ..old }
}

/// Whose payments are asked for, and in which coins, each by the number the
/// send screen gives it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Who {
    pub chain: u64,
    pub me: [u8; 20],
    pub coins: [(u8, [u8; 20]); 2],
}

fn pages(s: &Stretch, page: u64) -> impl Iterator<Item = (u64, u64)> {
    nonos_eth_rpc::block_pages(s.from, s.to, page)
}

/// The batch for `s`: the network's id, its newest block, and for each page
/// the transfers from the account and those to it.
pub fn request(who: &Who, s: &Stretch, page: u64) -> Vec<u8> {
    let at = who.coins.map(|(_, a)| a);
    let mut parts = Vec::from([request_chain_id(ID_CHAIN), request_block_number(ID_HEAD)]);
    for (range, id) in pages(s, page).zip((ID_PAGE..).step_by(2)) {
        parts.push(request_transfers(&at, &TRANSFER, (Some(&who.me), None), range, id));
        parts.push(request_transfers(&at, &TRANSFER, (None, Some(&who.me)), range, id + 1));
    }
    let refs: Vec<&[u8]> = parts.iter().map(Vec::as_slice).collect();
    request_batch(&refs)
}

fn party(topic: &[u8; 32]) -> Option<[u8; 20]> {
    let (zero, a) = topic.split_first_chunk::<12>()?;
    (*zero == [0; 12]).then_some(())?;
    a.try_into().ok()
}

/* The row of `log`, None for a transfer of nothing, or Err for a log that
 * is not what was asked. */
fn row(who: &Who, log: &Log, out: bool, (from, to): (u64, u64)) -> Result<Option<Seen>, ()> {
    let (asset, _) = *who.coins.iter().find(|(_, a)| *a == log.address).ok_or(())?;
    let [topic, payer, paid] = log.topics[..] else { return Err(()) };
    let (payer, paid) = (party(&payer).ok_or(())?, party(&paid).ok_or(())?);
    let mine = if out { payer } else { paid };
    if topic != TRANSFER || mine != who.me || !(from..=to).contains(&log.block) {
        return Err(());
    }
    let word: [u8; 32] = log.data[..].try_into().map_err(|_| ())?;
    let (high, low) = word.split_at(16);
    if high.iter().any(|b| *b != 0) {
        return Err(());
    }
    let amount = u128::from_be_bytes(low.try_into().map_err(|_| ())?);
    /* One to itself is in both lists: taken from the first. */
    if amount == 0 || (!out && payer == who.me) {
        return Ok(None);
    }
    let way = if out { Way::TokenOut(paid) } else { Way::TokenIn(payer) };
    let (chain, me, block, hash) = (who.chain, who.me, log.block, log.tx);
    Ok(Some(Seen { chain, me, way, asset, amount, block, at_s: 0, hash }))
}

/// The rows of the answer to `request`, dated from the node's newest block,
/// or None unless every page came whole from a node of the network asked.
pub fn answer(resp: &[u8], who: &Who, s: &Stretch, page: u64, now_s: u64) -> Option<Vec<Seen>> {
    let number = |id| object_for_id(resp, id).and_then(parse_u64);
    (number(ID_CHAIN)? == who.chain).then_some(())?;
    let head = number(ID_HEAD).filter(|h| *h >= s.to)?;
    let mut rows = Vec::new();
    for (range, id) in pages(s, page).zip((ID_PAGE..).step_by(2)) {
        for (id, out) in [(id, true), (id + 1, false)] {
            for log in parse_logs(object_for_id(resp, id)?)? {
                if let Some(r) = row(who, &log, out, range).ok()? {
                    rows.push(Seen { at_s: dated(r.block, head, now_s), ..r });
                }
            }
        }
    }
    Some(rows)
}
