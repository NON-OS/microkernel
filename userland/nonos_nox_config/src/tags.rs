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

//! The first word of every derived id: keccak256 of a versioned label, inside
//! abi.encode, never the raw string. Each id lives in its own space, so a
//! channel id can never be passed off as an order or a bond.
//!
//!   channelId = keccak256(abi.encode(CHANNEL_TAG, chainId, settlement, payer, payee,
//!                                    listingId, openNonce))
//!   orderId   = keccak256(abi.encode(ORDER_TAG, chainId, escrow, terms))
//!   bondId    = keccak256(abi.encode(BOND_TAG, payee, publisherKey))
//!   listingId = keccak256(abi.encode(LISTING_TAG, publisherKey, keccak256(appId)))
//!   releaseId = keccak256(abi.encode(RELEASE_TAG, listingId, keccak256(version)))
//!   refundCommit = keccak256(abi.encode(REFUND_TAG, refundTo, refundSalt))
//!
//! The work contracts (abi/NOX_WORK_V1.md section 3) add seven more: a
//! machine from its EK, its enrolment leaf, the TPM quote nonce, a measured
//! image, a bounty, its test vault and a jury. Version 1.2
//! (abi/NOX_WORK_V1_2.md) adds three: a release anchor, a proof bounty and a
//! the commitment of proof claim.

use crate::hex::hex32;

pub const CHANNEL_TAG: [u8; 32] =
    hex32("f95e9f681f7516c5560dd2a92b8923ef2f81c398b248fe4a198e639a4c29c5dd");
pub const ORDER_TAG: [u8; 32] =
    hex32("594b8b439878213a0e9d38906a542156dc8ba5805d7372e6ebe29d4fc2f057da");
pub const BOND_TAG: [u8; 32] =
    hex32("93653ab7449c54fb76d207fd75b8138d1c1adda4f0e20b1fb4a5e0b50f7acfe9");
pub const LISTING_TAG: [u8; 32] =
    hex32("fc28c341928084c4d621b5d5ca20ad5fe5f9626b525ba55ca86203e2b12545b4");
pub const RELEASE_TAG: [u8; 32] =
    hex32("77721460c4979894ffb77be556e591c2530f4f8cf95f1677009b6b0659ff9519");
pub const REFUND_TAG: [u8; 32] =
    hex32("f23dc5c999ebe275791128a480cc83d5d50ebc78da4c4e0cff83cd63f76d2524");

pub const MACHINE_TAG: [u8; 32] =
    hex32("4b0a8e28678f37468eeb6687c2b93321e34a74f2d2789605f6df2d99223be52b");
pub const ENROL_TAG: [u8; 32] =
    hex32("0b9e3c14506040646d7cf8f48669e70031be8ddcec9bead906afca9b14559884");
pub const QUOTE_TAG: [u8; 32] =
    hex32("ac44bbffc7dc33d58ff88cdbe74f0d695aca0114cb9100c9c7fb74a789d93d3d");
pub const IMAGE_TAG: [u8; 32] =
    hex32("633228099b7191b82bcf3ed5de7a0609f5d002adc3fcc10e9afb7fc069691331");
pub const BOUNTY_TAG: [u8; 32] =
    hex32("3b936c1c4de2bda4dcaa3d14dfcd2a8dbce6edc880cccc9273b3d1334eac8ba2");
pub const VAULT_TAG: [u8; 32] =
    hex32("73d3a317a97622bc1487af80d9eec9f89c80c314e4a80b88c938767317050bd6");
pub const JURY_TAG: [u8; 32] =
    hex32("00be27992531df99da948e024070dff3d3b8760f85f0dc7f1907117a15720ed4");

pub const ANCHOR_TAG: [u8; 32] =
    hex32("9776ed79da77f4caddfefd1f6c13acaa214c5be262cd17b8410a915003446fda");
pub const PROOF_BOUNTY_TAG: [u8; 32] =
    hex32("3a7746828903a1857a861fa52ff85d32332c41269991be2debef715f4e2a8681");
pub const PROOF_COMMIT_TAG: [u8; 32] =
    hex32("77f14e8ac51766a31f5c8bc5dd12e4c8f71bae9f3b5b45ca2ccf10fb9baac296");

/// Each tag beside the label it hashes, for the tests and for anyone checking.
pub const TAGS: [(&str, [u8; 32]); 16] = [
    ("NONOS.nox.channel.v1", CHANNEL_TAG),
    ("NONOS.nox.order.v1", ORDER_TAG),
    ("NONOS.nox.bond.v1", BOND_TAG),
    ("NONOS.nox.listing.v1", LISTING_TAG),
    ("NONOS.nox.release.v1", RELEASE_TAG),
    ("NONOS.nox.refund.v1", REFUND_TAG),
    ("NONOS.nox.machine.v1", MACHINE_TAG),
    ("NONOS.nox.enrol.v1", ENROL_TAG),
    ("NONOS.nox.quote.v1", QUOTE_TAG),
    ("NONOS.nox.image.v1", IMAGE_TAG),
    ("NONOS.nox.bounty.v1", BOUNTY_TAG),
    ("NONOS.nox.vault.v1", VAULT_TAG),
    ("NONOS.nox.jury.v1", JURY_TAG),
    ("NONOS.nox.anchor.v1", ANCHOR_TAG),
    ("NONOS.nox.proof.bounty.v1", PROOF_BOUNTY_TAG),
    ("NONOS.nox.proof.commit.v1", PROOF_COMMIT_TAG),
];
