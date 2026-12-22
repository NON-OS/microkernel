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
use crate::security::capsule_attest::{Admitted, MeasuredImage};
use crate::security::dev_roots::{authority_for, Authority};
use crate::security::local_build::rules::Refusal;
#[cfg(feature = "nonos-dev-attest")]
use crate::security::local_build::tool_why::Why;

/// The verdict over `image` of the enrolled slot that proved it: the tag of
/// this machine over `(digest, requested_caps)`, under its own root, enrolled now.
pub(super) fn proved(
    image: &MeasuredImage<'_>,
    trailer: &[u8],
    requested_caps: u64,
) -> Result<Admitted, LoadError> {
    let (root, _) = developer().map_err(|_| denied(NO_ROOT))?;
    crate::security::local_build::verify(trailer, image, requested_caps, &root)
        .ok_or_else(|| denied(NO_TAG))
}

// The Terminal sees one EACCES for both; the log tells the person which.
const NO_ROOT: &str = "no local root enrolled (Setup kept to NONOS software)";
const NO_TAG: &str = "the start tag does not verify for this program and caps";

fn denied(why: &str) -> LoadError {
    let line = alloc::format!("[CAP-DENY] local spawn: {why}");
    crate::sys::serial::println(line.as_bytes());
    LoadError::NotLocalBuild
}

/// The local-build root enrolled now and its authority, when it names a
/// developer. Enrolment is the consent of the person; a tag minted without
/// it starts nothing, and the tool form starts nothing either.
pub(super) fn developer() -> Result<([u8; 32], Authority), LoadError> {
    let root = crate::security::local_build::root().ok_or(LoadError::NotLocalBuild)?;
    match authority_for(&root) {
        Some(a @ Authority::Developer(_)) => Ok((root, a)),
        _ => Err(LoadError::NotLocalBuild),
    }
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

/// A refusal of the second step of the tool form, named in its line as the
/// local form names its own; the errno is the one the step always answered.
#[cfg(feature = "nonos-dev-attest")]
pub(super) fn tool_refused(why: Why, caller: u32, caps: u64) -> i64 {
    crate::sys::serial::println(why.line(caller, caps).as_bytes());
    why.errno()
}

/// `local.<first 8 bytes of the measurement>.<n>`: a label for logs and
/// listings, and nothing else. No authority, store, key or record is keyed
/// on it; the full measurement and the authority are what attestation holds.
pub(super) fn label(measurement: &[u8; 32]) -> String {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    let n = NEXT.fetch_add(1, Ordering::Relaxed);
    let mut name = String::from(LOCAL_PREFIX);
    name.push_str(&short(measurement));
    let _ = core::fmt::Write::write_fmt(&mut name, format_args!(".{n}"));
    name
}

/// The first 8 bytes of a measurement as 16 hex digits: the label of a
/// local build and the `measurement=` of the `[TOOL-START]` line.
pub(super) fn short(measurement: &[u8; 32]) -> String {
    let mut out = String::with_capacity(16);
    for b in &measurement[..8] {
        let _ = core::fmt::Write::write_fmt(&mut out, format_args!("{b:02x}"));
    }
    out
}

/// The prefix every local build's label starts with, and which no signed
/// capsule or service may take (services::registry::reserved).
const LOCAL_PREFIX: &str = "local.";
