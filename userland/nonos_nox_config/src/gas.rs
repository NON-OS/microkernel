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

//! Gas limits for the transactions the OS encodes itself.
//! Generous on purpose: the signer pays only for what is used, and a limit
//! too low reverts with the fee spent.

/// NOX approve(spender, amount).
pub const APPROVE_GAS: u64 = 80_000;
/// NoxSettlement open(payee, listingId, amount, expiry, reclaimTo).
pub const OPEN_GAS: u64 = 300_000;
/// NoxWorkSettlement buy(listingId, maxPrice): a paid install, its fee split
/// into the pools and the creator credited.
pub const BUY_GAS: u64 = 600_000;
/// NoxSettlement topUp(channelId, amount) (v1.4.7).
pub const TOPUP_GAS: u64 = 120_000;
/// NoxSettlement close(channelId) (v1.4.7).
pub const CLOSE_GAS: u64 = 150_000;
/// ShieldedPool claim(assetId, to): one token transfer out of the pool (v1.4.17).
pub const CLAIM_GAS: u64 = 150_000;
/// Escrow dispute(T, i, c_i, plainHash, proofs) from refundTo (v1.4.51):
/// two Merkle paths, a chunk hash and the slash of the bond.
pub const DISPUTE_GAS: u64 = 400_000;
/// Escrow refund(T, refundTo, refundSalt) from refundTo (v1.4.51).
pub const REFUND_GAS: u64 = 150_000;
/// The most gas the meter signs one settle() for, whatever settle estimate
/// says: twelve vouchers, each a signature recovery and a transfer.
pub const SETTLE_GAS_MAX: u64 = 3_000_000;

/// The most gas the OS signs one jury call for, whatever the estimate
/// says. A draw makes at most 64 tries; docs gas.md measures one that
/// seats five at 895,878, so 64 tries each at the cost of a whole seat
/// stay under this. The signer pays only the gas used.
pub const JURY_GAS_MAX: u64 = 12_000_000;

/// The most per gas the OS signs for: 1000 gwei, the wallet FEE_CEILING_WEI
///. The chain sets the base fee, so a lying fee
/// suggestion can overpay only the tip.
pub const MAX_FEE_PER_GAS: u128 = 1_000_000_000_000;
/// The most tip per gas the OS signs for: 10 gwei.
pub const MAX_PRIORITY_FEE_PER_GAS: u128 = 10_000_000_000;
