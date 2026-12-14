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

//! Whether two hosts gave the same answer to one request, by what the
//! request asks. The logs of a page are compared as logs, each with its
//! block and transaction; a call, a code or a nonce as the value it
//! answered. The head is the one exception: two honest hosts may be a block
//! apart, so the lower head is the answer, and every page then read is of
//! blocks both hosts hold. Pure.

use nonos_eth_rpc::{parse_logs, parse_u64, string_field};

pub(super) const SPLIT: &str = "Two nodes gave different answers about the pool: one of them \
                                lies, or a block landed while reading. Nothing was read or \
                                made; try again in a minute.";

/// The answer to `body`, `first` held to `second`.
pub(super) fn agreed(body: &[u8], first: Vec<u8>, second: &[u8]) -> Result<Vec<u8>, String> {
    let split = || String::from(SPLIT);
    match string_field(body, b"method") {
        Some(b"eth_blockNumber") => match (parse_u64(&first), parse_u64(second)) {
            (Some(a), Some(b)) if b < a => Ok(second.to_vec()),
            (Some(_), Some(_)) => Ok(first),
            _ => Err(split()),
        },
        Some(b"eth_getLogs") => match (parse_logs(&first), parse_logs(second)) {
            (Some(a), Some(b)) if a == b => Ok(first),
            _ => Err(split()),
        },
        Some(b"eth_chainId" | b"eth_getTransactionCount") => {
            match (parse_u64(&first), parse_u64(second)) {
                (Some(a), Some(b)) if a == b => Ok(first),
                _ => Err(split()),
            }
        }
        // eth_call, eth_getCode and any other: the result text, in any case.
        _ => match (string_field(&first, b"result"), string_field(second, b"result")) {
            (Some(a), Some(b)) if a.eq_ignore_ascii_case(b) => Ok(first),
            _ => Err(split()),
        },
    }
}

#[cfg(test)]
#[path = "pool_agree_test.rs"]
mod tests;
