// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The release's approvals of the floor's writes: for each command the pair
//! is written with (NV_Increment, NV_Write, NV_WriteLock) and each PCR 4
//! value the release approves (one per platform family), the approved policy
//! and the release key's ECDSA signature over `H(approved || FLOOR_REF)`.
//! They arrive beside the loader in `\EFI\nonos\floor.approval`: a signature
//! covers a PCR the loader itself feeds, so it cannot be inside it.
//!
//! Format: `NONOSFA1`, then entries of 100 bytes each: the command code
//! (u32, big-endian), the approved policy (32), r (32) and s (32). A file a
//! development image's scratch key signed (`make dev-floor-approve`) starts
//! `NONOSFD1` instead, so a boot log says so and a development approval is
//! never mistaken for a release's. The TPM checks every signature either
//! way, under the key this loader was built with. Pure.

use super::policy_digest::{approved, TPM_CC_NV_INCREMENT};

pub const MAGIC: &[u8; 8] = b"NONOSFA1";
/// The magic of approvals signed with a development image's scratch key.
pub const DEV_MAGIC: &[u8; 8] = b"NONOSFD1";
pub const ENTRY_LEN: usize = 100;
/// The most entries read: three commands for each of up to ten platform
/// families, with room to spare.
pub const ENTRIES_MAX: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Approval {
    pub cc: u32,
    pub approved: [u8; 32],
    pub r: [u8; 32],
    pub s: [u8; 32],
}

#[derive(Clone, Copy, Debug)]
pub struct Approvals {
    entries: [Option<Approval>; ENTRIES_MAX],
    dev: bool,
}

impl Approvals {
    pub const NONE: Approvals = Approvals { entries: [None; ENTRIES_MAX], dev: false };

    /// The file's approvals; `None` for a file of another shape. Each entry
    /// is checked by the TPM, so a forged one costs one refused
    /// VerifySignature and authorizes nothing.
    pub fn parse(bytes: &[u8]) -> Option<Approvals> {
        let (body, dev) = match bytes.strip_prefix(MAGIC.as_slice()) {
            Some(body) => (body, false),
            None => (bytes.strip_prefix(DEV_MAGIC.as_slice())?, true),
        };
        if body.len() % ENTRY_LEN != 0 || body.len() / ENTRY_LEN > ENTRIES_MAX {
            return None;
        }
        let mut out = Approvals { dev, ..Approvals::NONE };
        for (slot, e) in out.entries.iter_mut().zip(body.chunks_exact(ENTRY_LEN)) {
            *slot = Some(Approval {
                cc: u32::from_be_bytes(e[..4].try_into().ok()?),
                approved: e[4..36].try_into().ok()?,
                r: e[36..68].try_into().ok()?,
                s: e[68..100].try_into().ok()?,
            });
        }
        Some(out)
    }

    /// Whether nothing is approved: no file, or one with no entry.
    pub fn empty(&self) -> bool {
        self.entries.iter().all(Option::is_none)
    }

    /// Whether a development image's scratch key signed these.
    pub fn dev(&self) -> bool {
        self.dev
    }

    /// Whether these approve a raise of the floor at `pcr4`: a boot path the
    /// release did not measure has none, and its floor is held, not raised.
    pub fn cover(&self, pcr4: &[u8; 32]) -> bool {
        self.find(TPM_CC_NV_INCREMENT, &approved(TPM_CC_NV_INCREMENT, pcr4)).is_some()
    }

    /// The approval of `cc` in the policy a session holds, `approved`.
    pub fn find(&self, cc: u32, approved: &[u8; 32]) -> Option<&Approval> {
        self.entries.iter().flatten().find(|a| a.cc == cc && a.approved == *approved)
    }
}
