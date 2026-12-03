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

mod boot_fb;
mod boot_fb_rule;
mod external;
mod init;
mod list;
mod pci_record;
mod remove;
mod state;

// The ACPI broker's writers: a function powered up after the boot scan, the
// ports firmware calls external, the NUMA facts.
crate::arch::acpi_only! {
    mod add;
    mod numa;
    pub(in crate::hardware::broker) use add::add_pci_function;
    pub(in crate::hardware::broker) use external::mark as mark_external;
    pub(in crate::hardware::broker) use numa::set_numa_nodes;
}

pub use boot_fb::boot_fb_held;
pub use external::external_port_of;
pub use init::init_from_pci;
pub(super) use init::register_platform_device;
pub use list::{contains, list, list_by_class, list_shown};
pub(super) use list::{class_of, dma_coherent, flags_of, kind_of};
pub(in crate::hardware::broker) use remove::remove;
