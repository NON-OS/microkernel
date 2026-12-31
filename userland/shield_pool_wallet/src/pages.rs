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

//! One page of the history of the pool: its logs between two blocks, as
//! the events the core reads.

use nonos_eth_rpc::{
    parse_call_word, parse_logs, parse_u64, request_block_number, request_eth_call_at,
    request_logs, rpc_error,
};
use shield_pool_chain::{paid, settled, Event, Log, PAY_TOPIC, TRANSFER_TOPIC};
use stark8::keccak::keccak256;

use crate::{Chain, Stop};

/// The blocks of a page once a node refused the widest (LOG_PAGE_BLOCKS).
pub(crate) const PAGE_LEAST: u64 = 1_000;

/// The newest block the node knows.
pub(crate) fn head(chain: &mut dyn Chain) -> Result<u64, Stop> {
    let reply = chain.ask(&request_block_number(1)).map_err(Stop::Chain)?;
    parse_u64(&reply).ok_or(Stop::Reply)
}

/// One getter of the pool that answers a count below 2^64, at block `at`.
fn count_of(chain: &mut dyn Chain, pool: &[u8; 20], getter: &str, at: u64) -> Result<u64, Stop> {
    let selector = keccak256(getter.as_bytes());
    let call = request_eth_call_at(pool, selector.get(..4).ok_or(Stop::Reply)?, at, 1);
    let word = parse_call_word(&chain.ask(&call).map_err(Stop::Chain)?, 0).ok_or(Stop::Reply)?;
    let (high, low) = word.split_at(24);
    let low: [u8; 8] = low.try_into().map_err(|_| Stop::Reply)?;
    high.iter().all(|b| *b == 0).then(|| u64::from_be_bytes(low)).ok_or(Stop::Reply)
}

/// The transfers the pool had settled and the payments it had queued at
/// block `at`, the block the logs were read to.
pub(crate) fn counts(chain: &mut dyn Chain, pool: &[u8; 20], at: u64) -> Result<(u64, u64), Stop> {
    Ok((count_of(chain, pool, "count()", at)?, count_of(chain, pool, "tail()", at)?))
}

/// Why `reply` holds no logs: an error the node gave, or something else.
fn not_logs(reply: &[u8]) -> Stop {
    rpc_error(reply).map_or(Stop::Reply, |_| Stop::Refused)
}

/// The logs of `pool` with the topic of `signature` in the blocks
/// `from..=to`. A log of another address or topic is not what was asked.
fn logs(
    chain: &mut dyn Chain,
    pool: &[u8; 20],
    signature: &str,
    (from, to): (u64, u64),
) -> Result<Vec<(u64, Log)>, Stop> {
    let topic = keccak256(signature.as_bytes());
    let reply = chain.ask(&request_logs(pool, &topic, from, to, 1)).map_err(Stop::Chain)?;
    let read = parse_logs(&reply).ok_or_else(|| not_logs(&reply))?;
    let mut out = Vec::with_capacity(read.len());
    for log in read {
        let within = (from..=to).contains(&log.block);
        if log.address != *pool || log.topics.first() != Some(&topic) || !within {
            return Err(Stop::Reply);
        }
        out.push((log.block, Log { topics: log.topics, data: log.data }));
    }
    Ok(out)
}

/// The payments and then the transfers of the blocks `from..=to`, each in
/// the order the node returned them, which is chain order. Reading every
/// payment of a page before its transfers is sound: a payment only joins
/// the queue, and a transfer only names notes already in it. Each has its block.
pub(crate) fn page(
    chain: &mut dyn Chain,
    pool: &[u8; 20],
    blocks: (u64, u64),
) -> Result<Vec<(u64, Event)>, Stop> {
    let pays = logs(chain, pool, PAY_TOPIC, blocks)?;
    let transfers = logs(chain, pool, TRANSFER_TOPIC, blocks)?;
    let mut out = Vec::with_capacity(pays.len().saturating_add(transfers.len()));
    for (block, log) in &pays {
        out.push((*block, paid(log).map_err(Stop::Log)?));
    }
    for (block, log) in &transfers {
        out.push((*block, settled(log).map_err(Stop::Log)?));
    }
    Ok(out)
}
