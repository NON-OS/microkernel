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

//! A pin: the address of one contract on one chain, the block a log read
//! starts at, and the code the address must hold.

use crate::final_token::IMPLEMENTATION_SLOT;

/// What the code at a pinned address must be, as eth_getCode answers it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PinnedCode {
    /// keccak-256 of the whole runtime the address holds, its immutable
    /// section included, so the pin also fixes what the constructor was given.
    Runtime([u8; 32]),
    /// An ERC-1967 proxy whose implementation slot names `implementation`,
    /// which holds NONOS_NOX_FINAL: `hash` is keccak-256 of that runtime with
    /// its two __self words zeroed (final_token.rs).
    NoxFinal { implementation: [u8; 20], hash: [u8; 32] },
    /// Code never read into the tree: a Sepolia contract whose source is not
    /// here and whose chain the build tools do not read. It passes the gate
    /// unchecked, and mainnet and the devnet refuse it when the crate builds.
    Unread,
}

/// One contract on one chain: its address, the code it must hold, and the
/// block it was deployed in, where a log read starts. A block of 0 means not
/// known, and settle refuses log reads of that contract rather than page from
/// genesis (v1.4.9).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pin {
    pub address: [u8; 20],
    pub block: u64,
    pub code: PinnedCode,
}

impl Pin {
    /// Where the gate reads the code: the address itself, or a proxy
    /// implementation.
    pub const fn code_at(&self) -> [u8; 20] {
        match self.code {
            PinnedCode::NoxFinal { implementation, .. } => implementation,
            _ => self.address,
        }
    }

    /// The storage slot of `address` the gate reads too, when the pin is a
    /// proxy.
    pub const fn slot(&self) -> Option<[u8; 32]> {
        match self.code {
            PinnedCode::NoxFinal { .. } => Some(IMPLEMENTATION_SLOT),
            _ => None,
        }
    }

    /// Whether the pin names code at all.
    pub const fn read(&self) -> bool {
        !matches!(self.code, PinnedCode::Unread)
    }
}

/// A slot holding `address` from `block`, its code pinned by `code`.
pub const fn at(address: [u8; 20], block: u64, code: PinnedCode) -> Option<Pin> {
    Some(Pin { address, block, code })
}
