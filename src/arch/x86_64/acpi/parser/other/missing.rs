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

pub(crate) const NO_MCFG: &str = "[ACPI] no MCFG table that reads: PCI devices are reached \
     the older way, through I/O ports, so only the first 256 bytes of each one's settings, on the \
     first PCI segment, can be read";
pub(crate) const NO_HPET: &str = "[ACPI] no HPET table that reads: the clock's rate comes from \
     the processor or the old PIT timer instead of the HPET timer";
pub(crate) const NO_SRAT: &str =
    "[ACPI] no SRAT table that reads: all memory is treated as one bank";
/// No MADT that reads: nothing names the other processors or the
/// interrupt router, so this processor runs alone and no device wired to
/// the router is heard.
pub(crate) const NO_MADT: &str = "[ACPI] no MADT table that reads: one processor runs, and \
     devices wired to the interrupt router (I/O APIC) get no interrupts";
pub(crate) const NO_SLIT: &str =
    "[ACPI] no SLIT table that reads: how far apart the memory banks are is not known";

/// The RSDP the loader handed over does not read, so low memory is
/// searched; with none there either, no table is read.
pub(crate) const RSDP_HINT_NOT_READ: &str = "[ACPI] the firmware table pointer (RSDP) the \
     loader gave does not read; searching low memory for it";
pub(crate) const NO_RSDP: &str =
    "[ACPI] no firmware table pointer (RSDP) found: no firmware table is read";

/// The root tables: the XSDT that does not read gives way to the RSDT,
/// and with neither no table is read at all.
pub(crate) const XSDT_NOT_READ: &str =
    "[ACPI] the firmware's table list (XSDT) does not read; trying its older list (RSDT)";
pub(crate) const NO_ROOT: &str =
    "[ACPI] neither firmware table list (XSDT or RSDT) reads: no firmware table is read";

/// Said after a table kept on a bad sum: why it is read all the same.
pub(crate) const BAD_SUM_KEPT: &str = ": its bytes do not add up, as when firmware edits a table \
     at boot without fixing its checksum; refusing it would lose everything it lists";
/// The power processors' mailboxes and the serial console, named for what
/// they are beside their table's name.
pub(crate) const PCCT_IS: &str = "[ACPI] PCCT (the firmware's mailboxes to its own processors)";
pub(crate) const SPCR_IS: &str = "[ACPI] SPCR (the serial console the firmware names)";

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
