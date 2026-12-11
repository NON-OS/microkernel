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

//! The recorded SEV-SNP reports and certificates (vectors/snp/SOURCES.md),
//! and the policy each passes under.

use nsh_cvm::snp::{Product, SnpPolicy, Tcb};

pub const MILAN_A: &[u8] = include_bytes!("../vectors/snp/milan-a.report");
pub const MILAN_A_VCEK: &[u8] = include_bytes!("../vectors/snp/milan-a.vcek.der");
pub const MILAN_B: &[u8] = include_bytes!("../vectors/snp/milan-b.report");
pub const MILAN_B_VCEK: &[u8] = include_bytes!("../vectors/snp/milan-b.vcek.der");
pub const OTHER_CHIP_VCEK: &[u8] = include_bytes!("../vectors/snp/milan-other-chip.vcek.der");
pub const TURIN_VCEK: &[u8] = include_bytes!("../vectors/snp/turin.vcek.der");

/// The AMD revocation lists of each generation, as the Key Distribution
/// Service served them (vectors/snp/SOURCES.md).
pub const CRLS: [&[u8]; 3] = [
    include_bytes!("../vectors/snp/crl/milan.crl"),
    include_bytes!("../vectors/snp/crl/genoa.crl"),
    include_bytes!("../vectors/snp/crl/turin.crl"),
];

/// 2026-12-09 00:00:00 UTC, inside every list: from 2026-11-24 to
/// 2027-01-09 01:00:00 UTC.
pub const NOW: u64 = 1_796_774_400;
/// 2027-01-09 01:00:00 UTC, the nextUpdate of every list.
pub const NEXT_UPDATE: u64 = 1_799_456_400;

/// Every generation, each at the lowest TCB.
pub const ALL: [(Product, Tcb); 3] = [
    (Product::Milan, Tcb { fmc: 0, boot_loader: 0, tee: 0, snp: 0, microcode: 0 }),
    (Product::Genoa, Tcb { fmc: 0, boot_loader: 0, tee: 0, snp: 0, microcode: 0 }),
    (Product::Turin, Tcb { fmc: 0, boot_loader: 0, tee: 0, snp: 0, microcode: 0 }),
];

/// The TCB both Milan reports were signed under.
pub const MILAN_TCB: Tcb = Tcb { fmc: 0, boot_loader: 3, tee: 0, snp: 8, microcode: 115 };

/// A report MEASUREMENT and REPORT_DATA, read at their offsets.
pub fn measurement(report: &[u8]) -> [u8; 48] {
    report[0x90..0xc0].try_into().unwrap()
}

pub fn report_data(report: &[u8]) -> [u8; 64] {
    report[0x50..0x90].try_into().unwrap()
}

/// A policy that accepts exactly the measurement of `report`, at VMPL 0.
pub fn policy_for<'a>(
    measurements: &'a [[u8; 48]],
    products: &'a [(Product, Tcb)],
) -> SnpPolicy<'a> {
    SnpPolicy { products, measurements, vmpl: 0, min_guest_svn: 0, crls: &CRLS, now: NOW }
}
