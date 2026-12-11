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

//! The SEV-SNP ATTESTATION_REPORT (AMD, "SEV Secure Nested Paging Firmware
//! ABI Specification", 56860, table 23): 1184 bytes, little-endian, the
//! signature over the first 0x2A0 bytes. Versions 2, 3 and 5 share every
//! field read here; 3 and 5 add fields this check does not need.

/// The report size and the length the signature covers.
pub const REPORT_LEN: usize = 1184;
pub const SIGNED_LEN: usize = 0x2a0;
/// The report versions read.
pub const VERSIONS: [u32; 3] = [2, 3, 5];
/// SIGNATURE_ALGO: ECDSA P-384 with SHA-384.
pub const ECDSA_P384_SHA384: u32 = 1;

/// Guest policy bits (56860, table 9).
pub const POLICY_MIGRATE_MA: u64 = 1 << 18;
pub const POLICY_DEBUG: u64 = 1 << 19;
/// Bit 17 must be one in every policy.
pub const POLICY_RESERVED_ONE: u64 = 1 << 17;

/// The fields the check reads, borrowed from the report.
pub struct Report<'a> {
    pub bytes: &'a [u8; REPORT_LEN],
    pub version: u32,
    pub guest_svn: u32,
    pub policy: u64,
    pub vmpl: u32,
    pub signature_algo: u32,
    /// The TCB the report was signed under; the VCEK is derived for it.
    pub reported_tcb: u64,
    /// Bits 2 to 4 of the flags at 0x48: 0 a VCEK signed, 1 a VLEK.
    pub signing_key: u32,
    pub report_data: &'a [u8; 64],
    pub measurement: &'a [u8; 48],
    pub host_data: &'a [u8; 32],
    pub id_key_digest: &'a [u8; 48],
    pub chip_id: &'a [u8; 64],
    /// r and s, big-endian, from the 72-byte little-endian fields.
    pub r: [u8; 48],
    pub s: [u8; 48],
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn u64_at(b: &[u8], at: usize) -> u64 {
    u64::from(u32_at(b, at)) | (u64::from(u32_at(b, at + 4)) << 32)
}

fn arr<const N: usize>(b: &[u8; REPORT_LEN], at: usize) -> &[u8; N] {
    b[at..at + N].try_into().expect("in range")
}

/// One signature half: 72 bytes little-endian, the top 24 zero.
fn half(b: &[u8; REPORT_LEN], at: usize) -> Option<[u8; 48]> {
    if b[at + 48..at + 72].iter().any(|&x| x != 0) {
        return None;
    }
    let mut out = [0u8; 48];
    for (o, i) in out.iter_mut().zip(b[at..at + 48].iter().rev()) {
        *o = *i;
    }
    Some(out)
}

/// The report in `bytes`, which must be exactly one report of a version
/// read here. Fields are not judged; `check` does that.
pub fn parse(bytes: &[u8]) -> Option<Report<'_>> {
    let b: &[u8; REPORT_LEN] = bytes.try_into().ok()?;
    let version = u32_at(b, 0);
    if !VERSIONS.contains(&version) {
        return None;
    }
    Some(Report {
        bytes: b,
        version,
        guest_svn: u32_at(b, 0x04),
        policy: u64_at(b, 0x08),
        vmpl: u32_at(b, 0x30),
        signature_algo: u32_at(b, 0x34),
        reported_tcb: u64_at(b, 0x180),
        signing_key: (u32_at(b, 0x48) >> 2) & 0x7,
        report_data: arr(b, 0x50),
        measurement: arr(b, 0x90),
        host_data: arr(b, 0xc0),
        id_key_digest: arr(b, 0xe0),
        chip_id: arr(b, 0x1a0),
        r: half(b, 0x2a0)?,
        s: half(b, 0x2e8)?,
    })
}
