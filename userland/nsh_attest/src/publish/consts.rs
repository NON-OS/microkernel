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

//! The fixed shapes of a publish document and of the key that signs it.

use crate::consts::{AK_LEN, MAX_ATTEST, MAX_SIG};

/// The first eight bytes of the document.
pub const PUB_MAGIC: &[u8; 8] = b"NONOSPUB";
/// The only version this checker reads.
pub const PUB_VERSION: u32 = 1;
/// The context of the qualifying data: no other binding hashes under it.
pub const PUB_CONTEXT: &[u8] = b"nonos.attest.publish.v1";
/// The context the kernel derives the unique field of the publish template
/// under, from the developer key. The point it gives is not derived from
/// it here: a verifier holds only the point.
pub const KEY_CONTEXT: &str = "NONOS publish attestation key v1";
/// The PCRs a publish quote selects, in the order its digest covers them:
/// the two the loader extends outside the firmware log.
pub const PUB_PCRS: [u8; 2] = [8, 9];
/// The owner hierarchy, the parent the qualified name of the key is under.
pub const TPM_RH_OWNER: u32 = 0x4000_0001;
/// The attributes of the publish key: fixed to the TPM and its parent,
/// made by the TPM, restricted, signing; those of the machine key.
pub const PUB_ATTRIBUTES: u32 = 0x0005_0072;
/// magic, version, head, app_key, pcr8, pcr9, then each sized field at its cap.
pub const MAX_PUB: usize = 8 + 4 + 4 * 32 + (4 + MAX_ATTEST) + (4 + MAX_SIG) + (4 + AK_LEN);
