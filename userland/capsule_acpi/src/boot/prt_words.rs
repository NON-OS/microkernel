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

//! A PCI interrupt route the ACPI service refused, in words a person reads
//! (`report_prt`): which entry of which bridge's _PRT, and why. A refused
//! route is one the service will not stand behind; the bridge's other
//! routes are kept. Pure: the host proofs mount this file as it is.

use nonos_aml::platform::PrtWhy;

/// Before the entry's place in the table, counted from 0.
pub(crate) const HEAD: &[u8] = b"The PCI interrupt route at entry ";
/// Before the bridge's path.
pub(crate) const UNDER: &[u8] = b" of ";
pub(crate) const REFUSED: &[u8] = b"'s routing table (_PRT) was refused: ";
pub(crate) const KEPT: &[u8] = b"; the bridge's other routes are kept";
/// Before the count past the bound, and after it the bridge's path.
pub(crate) const TOO_MANY: &[u8] = b"PCI interrupt routes past the first ";
// Said as: "<n> PCI interrupt routes past the first 512 refused, more than
// any bridge has: <path>".
pub(crate) const TOO_MANY_END: &[u8] = b" refused, more than any bridge has: ";

/// Why an entry was refused.
pub(crate) fn why(w: PrtWhy) -> &'static [u8] {
    match w {
        PrtWhy::NotPackage => b"it is not a package",
        PrtWhy::TooFew => b"it has fewer than its four parts",
        PrtWhy::NotInteger => b"its address, pin or index is not a number",
        PrtWhy::WideAddress => b"its address does not fit 32 bits",
        PrtWhy::NoSuchPin => b"its pin is past the fourth (INTD)",
        PrtWhy::BadSource => b"its source is neither zero nor a device",
    }
}

/// Why an entry whose link device faulted was refused.
pub(crate) const LINK: &[u8] = b"the link device it names failed to give its interrupts (_CRS)";
