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

//! What the boot says when a table it reads is absent, refused or names
//! nothing, and what the kernel does instead. Pure: the host proofs mount
//! this file as it is.

pub(crate) const NO_MCFG: &str = "[ACPI] no MCFG that reads: PCI config goes through \
     ports 0xCF8/0xCFC, segment 0 only, the first 256 bytes of each function";
pub(crate) const NO_HPET: &str =
    "[ACPI] no HPET that reads: the TSC is calibrated from CPUID or the PIT, not the HPET";
pub(crate) const NO_SRAT: &str = "[ACPI] no SRAT that reads: one memory node";
pub(crate) const NO_SLIT: &str =
    "[ACPI] no SLIT that reads: the distance between memory nodes is not known";

/// The RSDP the loader handed over does not read, so low memory is
/// searched; with none there either, no table is read.
pub(crate) const RSDP_HINT_NOT_READ: &str =
    "[ACPI] RSDP the loader gave does not read; searching low memory";
pub(crate) const NO_RSDP: &str = "[ACPI] no RSDP that reads: no ACPI table is read";

/// The root tables: the XSDT that does not read gives way to the RSDT,
/// and with neither no table is read at all.
pub(crate) const XSDT_NOT_READ: &str = "[ACPI] XSDT not read; trying the RSDT";
pub(crate) const NO_ROOT: &str = "[ACPI] no XSDT or RSDT that reads: no ACPI table is read";

/// Which of the tables gave the kernel something it uses.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Read {
    pub mcfg: bool,
    pub hpet: bool,
    pub srat: bool,
    pub slit: bool,
}

/// The line for each table that gave nothing. With one memory node there
/// is no distance to know, so a missing SLIT is said only beside an SRAT.
pub(crate) fn lines(r: Read) -> impl Iterator<Item = &'static str> {
    let all =
        [(r.mcfg, NO_MCFG), (r.hpet, NO_HPET), (r.srat, NO_SRAT), (r.slit || !r.srat, NO_SLIT)];
    all.into_iter().filter(|(read, _)| !read).map(|(_, line)| line)
}
