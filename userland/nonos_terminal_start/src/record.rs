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
//! The Marketplace window asks the Terminal to start an app built and
//! The record ASK_ENROL reads (the kernel workbench_consent/enrol.rs): the
//! measurement of the app, its caps and its release number, both little
//! endian, then its v5 trailer at slot 0.

/// The v5 trailer at slot 0 (`nonos_attest_path::LEN_V5`).
pub const TRAILER_LEN: usize = 266;
/// The record of ASK_ENROL (the kernel ENROL_LEN).
pub const RECORD_LEN: usize = 32 + 8 + 8 + TRAILER_LEN;

/// The release the strip shows: the first 8 bytes of the package hash,
/// read as the 16 hex digits the keyring numbers a publish with.
pub fn release_number(measurement: &[u8; 32]) -> u64 {
    let mut b = [0u8; 8];
    b.copy_from_slice(&measurement[..8]);
    u64::from_be_bytes(b)
}

/// The record for `measurement`, `caps` and a trailer of exactly
/// `TRAILER_LEN` bytes; None for any other trailer.
pub fn record(measurement: &[u8; 32], caps: u64, trailer: &[u8]) -> Option<[u8; RECORD_LEN]> {
    (trailer.len() == TRAILER_LEN).then_some(())?;
    let mut r = [0u8; RECORD_LEN];
    r[..32].copy_from_slice(measurement);
    r[32..40].copy_from_slice(&caps.to_le_bytes());
    r[40..48].copy_from_slice(&release_number(measurement).to_le_bytes());
    r[48..].copy_from_slice(trailer);
    Some(r)
}
