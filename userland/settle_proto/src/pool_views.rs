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

//! The settlement and escrow reads for ended fee-pool epochs.

use nonos_nox_config::{deployed, Contract, Pin, PinnedCode};

/// Which fee ledger holds a pool. Settlement and escrow have distinct epochs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PoolSource {
    /// NoxWorkSettlement.
    Settlement,
    /// NoxChunkEscrow.
    Escrow,
}

impl PoolSource {
    /// The view IDs for the current epoch and an account share, respectively.
    pub fn views(self) -> (u16, u16) {
        match self {
            Self::Settlement => (83, 84),
            Self::Escrow => (85, 86),
        }
    }

    /// The pinned runtime, or none when this network has no readable fee ledger.
    pub fn pin(self, chain_id: u64) -> Option<Pin> {
        let contract = match self {
            Self::Settlement => Contract::Settlement,
            Self::Escrow => Contract::Escrow,
        };
        let pin = deployed(chain_id, contract).ok()?;
        matches!(pin.code, PinnedCode::Runtime(_)).then_some(pin)
    }

    /// Which fee ledger a read refers to, or none for its ordinary views.
    pub fn for_view(view: u16) -> Option<Self> {
        match view {
            83 | 84 => Some(Self::Settlement),
            85 | 86 => Some(Self::Escrow),
            _ => None,
        }
    }
}
