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
//! The hash chain over a log: the header starts it, and every record
//! whole bytes, head and body, fold into it in order. A seal record carries
//! the chain as it stood before the seal, so a log cut anywhere after a
//! seal still proves everything up to it.

use nonos_hash::Sha256;

pub const CHAIN_DOMAIN: &[u8] = b"NONOS.eventlog.chain.v1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Chain([u8; 32]);

impl Chain {
    pub fn start(header: &[u8]) -> Chain {
        let mut h = Sha256::new();
        h.update(CHAIN_DOMAIN);
        h.update(header);
        Chain(h.finalize())
    }

    pub fn fold(&mut self, record: &[u8]) {
        let mut h = Sha256::new();
        h.update(&self.0);
        h.update(record);
        self.0 = h.finalize();
    }

    pub fn bytes(&self) -> [u8; 32] {
        self.0
    }
}
