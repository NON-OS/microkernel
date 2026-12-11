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

use super::policy::{owner_caps, required_caps};
use crate::capabilities::Capability;

const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");

/// (capsule dir, service name, required caps) from each Capsule.mk.
fn capsules() -> Vec<(String, String, u64)> {
    let mut found = Vec::new();
    for e in std::fs::read_dir(format!("{ROOT}/userland")).expect("userland") {
        let mk = e.expect("entry").path().join("Capsule.mk");
        let Ok(text) = std::fs::read_to_string(&mk) else { continue };
        let field = |key: &str| {
            text.lines()
                .find(|l| l.split_whitespace().next() == Some(key))
                .and_then(|l| l.split_once(":=").map(|(_, v)| v.trim().to_string()))
        };
        let (Some(endpoint), Some(caps)) = (field("CAPSULE_SERVICE_ENDPOINT"), field("CAPSULE_REQUIRED_CAPS")) else {
            continue;
        };
        let Some(name) = endpoint.rsplit(':').next().filter(|n| !n.is_empty()) else { continue };
        let Ok(bits) = u64::from_str_radix(caps.trim_start_matches("0x"), 16) else { continue };
        found.push((mk.display().to_string(), name.to_string(), bits));
    }
    found
}

/// The crypto capsule registers crypto_pool at spawn (NKA-2026-142 made
/// callers of it hold Crypto, and the owner check asked it of the capsule
/// too, which holds 0x18: the endpoint collided and the desktop never came).
#[test]
fn every_capsule_holds_what_registering_its_endpoint_asks() {
    let all = capsules();
    assert!(all.len() > 100, "the capsules were read: {}", all.len());
    let refused: Vec<_> = all
        .iter()
        .filter(|(_, name, held)| owner_caps(name, required_caps(name, Capability::IPC.bit())) & !held != 0)
        .collect();
    assert!(refused.is_empty(), "these capsules cannot register their own endpoint: {refused:?}");
}

#[test]
fn callers_of_crypto_pool_still_need_crypto() {
    let ipc = Capability::IPC.bit();
    assert_ne!(required_caps("crypto_pool", ipc) & Capability::Crypto.bit(), 0);
    assert_eq!(owner_caps("crypto_pool", required_caps("crypto_pool", ipc)), ipc);
    let keyring = required_caps("keyring", ipc);
    assert_eq!(owner_caps("keyring", keyring), keyring, "the keyring holds what it asks");
}
