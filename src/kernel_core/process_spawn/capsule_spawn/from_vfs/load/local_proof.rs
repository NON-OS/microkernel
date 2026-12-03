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

//! What proves a local-form spawn, what a refusal answers, and its child's
//! label (local_child.rs). Another machine's root never proves here: its key
//! is not in this kernel, and a vendor-signed program goes the signed way.

use alloc::string::String;
use core::sync::atomic::{AtomicU64, Ordering};

use super::super::error::LoadError;
use crate::security::dev_roots::{authority_for, Authority};
use crate::security::local_build::rules::Refusal;

/// The measurement, and the enrolled slot that proved it: this machine's tag
/// over `(measure(elf), requested_caps)`, under its own root, enrolled now.
pub(super) fn proved(
    elf: &[u8],
    trailer: &[u8],
    requested_caps: u64,
) -> Result<([u8; 32], Authority), LoadError> {
    let root = crate::security::local_build::root().ok_or(LoadError::NotLocalBuild)?;
    // Enrolment is the person's consent; a tag minted without it starts nothing.
    let authority = match authority_for(&root) {
        Some(a @ Authority::Developer(_)) => a,
        _ => return Err(LoadError::NotLocalBuild),
    };
    let digest = crate::security::capsule_attest::measure::measure(elf);
    let measurement = crate::security::local_build::verify(trailer, &digest, requested_caps, &root)
        .ok_or(LoadError::NotLocalBuild)?;
    Ok((measurement, authority))
}

pub(super) fn refused(caller: u32, why: Refusal) -> LoadError {
    let line = alloc::format!("[CAP-DENY] local spawn: parent pid={caller} refused: {why:?}");
    crate::sys::serial::println(line.as_bytes());
    match why {
        Refusal::NotLocalBuild => LoadError::NotLocalBuild,
        Refusal::BeyondCeiling => LoadError::BeyondCeiling,
        Refusal::NoProcessSpawn | Refusal::BeyondCaller => LoadError::BeyondParent,
    }
}

/// `local.<first 8 bytes of the measurement>.<n>`: a label for logs and
/// listings, and nothing else. No authority, store, key or record is keyed
/// on it; the full measurement and the authority are what attestation holds.
pub(super) fn label(measurement: &[u8; 32]) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let mut name = String::from(LOCAL_PREFIX);
    for b in &measurement[..8] {
        let _ = core::fmt::Write::write_fmt(&mut name, format_args!("{b:02x}"));
    }
    let _ = core::fmt::Write::write_fmt(&mut name, format_args!(".{n}"));
    name
}

/// The prefix every local build's label starts with, and which no signed
/// capsule or service may take (services::registry::reserved).
const LOCAL_PREFIX: &str = "local.";
