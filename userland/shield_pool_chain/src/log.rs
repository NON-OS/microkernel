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

//! One pool log: its topics and its data, as an RPC node returns them.

use stark8::keccak::keccak256;

use crate::calldata::{u64_of, word_at};
use crate::Refused;

/// `Pay(uint256 indexed index, bytes32 cm, bytes32 payment)`.
pub const PAY_TOPIC: &str = "Pay(uint256,bytes32,bytes32)";
/// `Transfer(uint256 indexed index, bytes32 record)`.
pub const TRANSFER_TOPIC: &str = "Transfer(uint256,bytes32)";

/// A log of the pool contract.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Log {
    pub topics: Vec<[u8; 32]>,
    pub data: Vec<u8>,
}

impl Log {
    /// The indexed `index` and the `words` data words of the event named by
    /// `signature`; refused for any other event or a log of another shape.
    pub(crate) fn read(
        &self,
        signature: &str,
        words: usize,
    ) -> Result<(u64, Vec<[u8; 32]>), Refused> {
        let [topic, index] = self.topics.as_slice() else { return Err(Refused::NotTheLog) };
        if *topic != keccak256(signature.as_bytes()) {
            return Err(Refused::NotTheLog);
        }
        if self.data.len() != 32 * words {
            return Err(Refused::Malformed);
        }
        let data = (0..words).map(|i| word_at(&self.data, i)).collect::<Option<Vec<_>>>();
        Ok((u64_of(index).ok_or(Refused::Malformed)?, data.ok_or(Refused::Malformed)?))
    }
}
