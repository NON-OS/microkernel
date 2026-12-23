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

//! What an entry will need from this machine, read before it is chosen so
//! the menu can say up front that a boot will be refused. It mirrors the
//! policy in security/enforce (core.rs and modes/), which stays the only
//! check: this list decides nothing, it only names what that check will.

use super::entries::Pick;
use crate::menu::{MenuAction, SecurityMode};
use crate::security::{SecurityContext, SecurityPolicy};

/// The policy `action` runs under: the menu can raise the build floor, never
/// lower it, and so can the saved policy of setup, for Standard alone
/// (`raised`). None for an entry that boots nothing.
pub(super) fn policy_of(action: Pick, raised: bool) -> Option<SecurityPolicy> {
    let Pick::Run(action) = action else {
        return None;
    };
    let asked = match action {
        MenuAction::Shutdown => return None,
        MenuAction::Boot(SecurityMode::Hardened) => SecurityPolicy::Hardened,
        MenuAction::Boot(SecurityMode::Standard) if raised => SecurityPolicy::Hardened,
        _ => SecurityPolicy::Standard,
    };
    Some(SecurityPolicy::from_build().stricter(asked))
}

/// Whether `action` is refused where the TPM keeps no rollback floor
/// (boot/crypto/rollback/floor.rs).
pub(super) fn needs_floor(action: Pick, policy: SecurityPolicy) -> bool {
    policy == SecurityPolicy::Hardened || action == Pick::Run(MenuAction::NetworkIsolated)
}

/// Every requirement of `policy`, and whether this machine meets it: the
/// one list the menu reads, on the display and as lines. `floor`: whether
/// the rollback floor is there, for an entry that needs it.
pub(super) fn needs(s: &SecurityContext, policy: SecurityPolicy, floor: Option<bool>) -> Needs {
    let mut n = Needs { list: [(b"" as &[u8], false); 8], len: 0 };
    n.add(s.blake3_health_ok && s.ed25519_health_ok, b"crypto self-test");
    n.add(s.production_keys_loaded && s.key_count > 0, b"signing keys");
    if policy == SecurityPolicy::Development {
        return n;
    }
    n.add(s.hardware_rng_available, b"hardware RNG");
    if policy == SecurityPolicy::Hardened {
        n.add(s.secure_boot_enabled, b"Secure Boot");
        n.add(s.platform_key_present, b"PK");
        n.add(s.signature_database_valid, b"db");
        n.add(s.measured_boot_active, b"TPM 2.0");
    }
    if let Some(kept) = floor {
        n.add(kept, b"rollback floor");
    }
    n
}

/// Up to eight requirements, each with whether it is met.
pub(super) struct Needs {
    pub list: [(&'static [u8], bool); 8],
    pub len: usize,
}

impl Needs {
    fn add(&mut self, met: bool, name: &'static [u8]) {
        if self.len < self.list.len() {
            self.list[self.len] = (name, met);
            self.len += 1;
        }
    }

    pub fn as_slice(&self) -> &[(&'static [u8], bool)] {
        &self.list[..self.len]
    }
}
