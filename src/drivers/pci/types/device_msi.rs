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

//! `PciDevice::disable_msi` and `disable_msix` on x86_64, whose LAPIC
//! message format they encode; enabling is left to the interrupt broker
//! through remapping.

// MSI and MSI-X delivery here is written in terms of the local APIC: the
// message address names an APIC ID and the message data carries an
// interrupt vector. An arm64 machine routes the same PCI messages through
// the ITS of the GIC, addressed by device ID and translated through tables the
// interrupt controller owns, so none of this transfers. These two stay
// with the architecture whose message format they encode. They turn a
// function MSI or MSI-X off; turning one on, with a message naming the
// local APIC, is the broker alone (irq/bind), through interrupt
// remapping.
#[cfg(target_arch = "x86_64")]
impl super::device::PciDevice {
    pub fn disable_msix(&mut self) -> Result<(), crate::drivers::pci::error::PciError> {
        let msix =
            self.msix.as_ref().ok_or(crate::drivers::pci::error::PciError::MsixNotSupported)?;
        let config = crate::drivers::pci::config::ConfigSpace::new(self.address);
        crate::drivers::pci::msi::disable_msix(&config, msix)
    }

    pub fn disable_msi(&mut self) -> Result<(), crate::drivers::pci::error::PciError> {
        let msi = self.msi.as_ref().ok_or(crate::drivers::pci::error::PciError::MsiNotSupported)?;
        let config = crate::drivers::pci::config::ConfigSpace::new(self.address);
        crate::drivers::pci::msi::disable_msi(&config, msi)
    }
}
