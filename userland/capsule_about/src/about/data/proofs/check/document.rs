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

//! The checks on one document, in the order they run. The first that fails
//! names itself and ends the check.

use alloc::boxed::Box;
use alloc::string::String;

use nsh_attest::consts::REPLAYED_PCRS;
use nsh_attest::log::replay;
use nsh_attest::{steps, Doc, Refusal};

use super::super::judge::signed::{Checked, Signed};

/// A document and what was read around it.
pub struct Taken<'a> {
    pub document: &'a [u8],
    pub challenge: &'a [u8; 32],
    /// The registry entries, byte for byte, read before and after asking.
    pub before: &'a [u8],
    pub after: &'a [u8],
    pub asked: String,
    pub at_ms: Option<u64>,
}

pub fn check(t: Taken<'_>) -> Signed {
    let Ok(doc) = Doc::parse(t.document) else {
        return Signed::Malformed;
    };
    // The kernel says itself that a program runs which it could not record.
    if !doc.registry_complete {
        return Signed::Failed("a complete list");
    }
    if let Err(name) = genuine(&doc, t.challenge) {
        return Signed::Failed(name);
    }
    // Only now is the root the one the TPM signed, so a list that does not
    // fold to it is either a list that moved or a false one.
    let folds = |e: &[u8]| steps::fold(e) == *doc.registry_root;
    if !folds(t.before) && !folds(t.after) {
        return match t.before == t.after {
            true => Signed::Failed("the list of programs"),
            false => Signed::Changed,
        };
    }
    if t.before != t.after {
        return Signed::Changed;
    }
    if steps::set_of(t.after) != *doc.release_set {
        return Signed::Failed("the set of programs");
    }
    if doc.capsule_count as usize != t.after.len() / ENTRY_LEN {
        return Signed::Failed("the count of programs");
    }
    match log_holds(&doc) {
        Ok(log) => Signed::Checked(Box::new(checked(&doc, log, (t.asked, t.at_ms)))),
        Err(name) => Signed::Failed(name),
    }
}

/// Bytes of one registry entry: pid, measurement, capabilities, authority.
const ENTRY_LEN: usize = 4 + 32 + 8 + 1;

/// The TPM signed this, over these values, for this challenge.
fn genuine(doc: &Doc<'_>, sent: &[u8; 32]) -> Result<(), &'static str> {
    if doc.challenge != sent {
        return Err("the challenge");
    }
    steps::quote(doc).map_err(|r| match r {
        Refusal::Signature | Refusal::Signer => "the signature",
        Refusal::Binding => "what the signature covers",
        Refusal::Selection | Refusal::PcrDigest => "the registers",
        _ => "the form of the quote",
    })
}

/// Whether the log of the firmware gives the signed registers. An empty log
/// settles nothing and is said; one that gives other values is a failure.
fn log_holds(doc: &Doc<'_>) -> Result<bool, &'static str> {
    if doc.log.is_empty() {
        return Ok(false);
    }
    let r = replay(doc.log).map_err(|_| "the log of the firmware")?;
    let same = |i: &u8| doc.pcr(*i) == r.pcrs.get(usize::from(*i));
    match REPLAYED_PCRS.iter().all(same) {
        true => Ok(true),
        false => Err("the log of the firmware"),
    }
}

fn checked(doc: &Doc<'_>, log: bool, (asked, at_ms): (String, Option<u64>)) -> Checked {
    let register = |i| doc.pcr(i).copied().unwrap_or([0; 32]);
    Checked {
        registry: *doc.registry_root,
        entries: doc.capsule_count,
        pcr8: register(8),
        pcr9: register(9),
        log,
        unit: unit(doc.iommu_vendor),
        dma_held: doc.iommu_enforcing
            && doc.unconfined_grants == 0
            && doc.identity_devices == 0
            && unit(doc.iommu_vendor).is_some(),
        unconfined: doc.unconfined_grants,
        open_devices: doc.identity_devices,
        asked,
        at_ms,
        quote: doc.attest.to_vec(),
        signature: doc.signature.to_vec(),
        key: *doc.ak_public,
    }
}

const fn unit(vendor: u8) -> Option<&'static str> {
    match vendor {
        1 => Some("Intel VT-d"),
        2 => Some("AMD-Vi"),
        3 => Some("Arm SMMUv3"),
        4 => Some("Apple DART"),
        _ => None,
    }
}
