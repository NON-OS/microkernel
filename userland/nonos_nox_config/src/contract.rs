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

//! The contracts the OS calls, reads or signs for. NOX is the kept token; the
//! rest are the new marketplace set of the project, the Shield pool a
//! meter is funded from, that pool AmountPolicy (v1.4.17), and the work
//! contracts' jury, which holds appeal deposits (abi/NOX_WORK_V1.md), and its
//! two clients, the release registry and the proof bounty (abi/NOX_WORK_V1_2.md),
//! and the TPM challenge, which opens juries on machines of the bond
//! (nox/vyper/docs/specification-tpm-challenge.md).

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Contract {
    NoxToken,
    Settlement,
    Escrow,
    PublisherBond,
    ListingRegistry,
    ProofAnchor,
    ShieldPool,
    AmountPolicy,
    Jury,
    ReleaseRegistry,
    ProofBounty,
    TpmChallenge,
}

/// Every contract, in the order settle checks them at start.
pub const CONTRACTS: [Contract; 12] = [
    Contract::NoxToken,
    Contract::Settlement,
    Contract::Escrow,
    Contract::PublisherBond,
    Contract::ListingRegistry,
    Contract::ProofAnchor,
    Contract::ShieldPool,
    Contract::AmountPolicy,
    Contract::Jury,
    Contract::ReleaseRegistry,
    Contract::ProofBounty,
    Contract::TpmChallenge,
];
