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

//! What reading the tools list comes to (adr/0024), pure, so `kernel_proofs`
//! holds every case: what is held for the boot, and what is asked again.

/// The bytes of the list page, `nonos_toolchain_bundle::LIST_LEN`.
pub(crate) const PAGE: u64 = 4096;
/// The sector the GPT counts in.
pub(crate) const SECTOR: u64 = 512;

/// One answer of the list read.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Outcome<T, E> {
    /// The bundles the list places. Held.
    Bundles(T),
    /// The kernel bakes no record, so no bundle can be served. Held, quiet.
    NoRecords,
    /// The kept disk names no tools partition. Held, quiet.
    NoTools,
    /// The partition is shorter than the list page, or past u64 bytes;
    /// nothing is read. Held, said once.
    Short,
    /// The list the parser refused. Held, said once.
    Refused(E),
    /// No disk is kept yet, or the read failed. Not held: asked again.
    NotYet,
}

/// The list read for `records` baked records. `kept` says whether a disk
/// is kept, and may keep one; `tools` gives the tools partition (first
/// sector, sectors) the kept disk names, and is asked only after `kept`,
/// since the disk it names may be the one `kept` just kept. `read` reads
/// the page at a sector of the kept disk and is asked only for a partition
/// that holds the page; `parse` gets the page and the partition length in
/// bytes.
pub(crate) fn decide<P, T, E>(
    records: usize,
    kept: impl FnOnce() -> bool,
    tools: impl FnOnce() -> Option<(u64, u64)>,
    read: impl FnOnce(u64) -> Option<P>,
    parse: impl FnOnce(P, u64) -> Result<T, E>,
) -> Outcome<T, E> {
    if records == 0 {
        return Outcome::NoRecords;
    }
    if !kept() {
        return Outcome::NotYet;
    }
    let Some((first, sectors)) = tools() else { return Outcome::NoTools };
    let Some(len) = sectors.checked_mul(SECTOR).filter(|&l| l >= PAGE) else {
        return Outcome::Short;
    };
    let Some(page) = read(first) else { return Outcome::NotYet };
    match parse(page, len) {
        Ok(found) => Outcome::Bundles(found),
        Err(e) => Outcome::Refused(e),
    }
}
