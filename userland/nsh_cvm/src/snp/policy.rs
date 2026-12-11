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

//! What the client accepts of an SEV-SNP guest, and what a passed check
//! tells it.

use super::product::{Product, Tcb};

/// The client SEV-SNP policy. Every field is set by the client; nothing
/// in it comes from the host.
pub struct SnpPolicy<'a> {
    /// The generations accepted, each with the lowest TCB it accepts. A
    /// generation not listed is refused at the chain, its keys unused.
    pub products: &'a [(Product, Tcb)],
    /// The launch digests of the accepted releases: MEASUREMENT as the
    /// release build computes it for its firmware, kernel and vCPU count.
    pub measurements: &'a [[u8; 48]],
    /// The VMPL the report must have been asked for at: 0 for a guest
    /// that runs at the top level, or the level a service module leaves it.
    pub vmpl: u32,
    /// The lowest GUEST_SVN accepted.
    pub min_guest_svn: u32,
    /// AMD revocation lists, DER, as the Key Distribution Service serves
    /// them. Each accepted generation needs one its ARK signed that covers
    /// `now`.
    pub crls: &'a [&'a [u8]],
    /// The time of the check, in seconds since 1970, from the clock of the
    /// client.
    pub now: u64,
}

/// Which kind of key signed the report.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyKind {
    /// Versioned Chip Endorsement Key: one chip, one TCB.
    Vcek,
    /// Versioned Loaded Endorsement Key: one per cloud provider and TCB, no
    /// chip named.
    Vlek,
}

/// What a passed check establishes.
#[derive(Clone, Copy, Debug)]
pub struct SnpVerdict {
    pub product: Product,
    pub key: KeyKind,
    pub tcb: Tcb,
    /// The index of the accepted measurement the report carries.
    pub release: usize,
    pub chip_id: [u8; 64],
    /// HOST_DATA as the hypervisor set it: reported, never trusted.
    pub host_data: [u8; 32],
}

/// Whether two byte strings are equal, in time that depends on their
/// length alone.
pub fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}
