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

//! One log of the pool: its topics and its data.

use stark8::keccak::keccak256;

use crate::calldata::u64_of;
use crate::Refused;

/// `Pay(index, cm, asset, payment)`: a public payment queued.
pub const PAY_TOPIC: &str = "Pay(uint256,bytes32,address,bytes)";
/// `Transfer(index, record, idx)`: a record settled.
pub const TRANSFER_TOPIC: &str = "Transfer(uint256,bytes,uint256[])";

/// A log as `eth_getLogs` returns it, from the pool address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Log {
    pub topics: Vec<[u8; 32]>,
    pub data: Vec<u8>,
}

impl Log {
    /// The indexed `index` of the event named by `signature`; refused for
    /// any other event, or data that is not whole words.
    pub(crate) fn index_of(&self, signature: &str) -> Result<u64, Refused> {
        let [topic, index] = self.topics.as_slice() else { return Err(Refused::NotTheLog) };
        if *topic != keccak256(signature.as_bytes()) {
            return Err(Refused::NotTheLog);
        }
        if !self.data.len().is_multiple_of(32) {
            return Err(Refused::Malformed);
        }
        u64_of(index).ok_or(Refused::Malformed)
    }
}
