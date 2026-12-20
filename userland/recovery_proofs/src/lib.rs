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

//! Host proofs for the Recovery entry of the boot menu, from the key to what
//! the kernel starts. The loader files and the kernel files are mounted by
//! `#[path]` at the module names they use for each other (`crate::menu`,
//! `crate::handoff` for the loader; `crate::boot::handoff`,
//! `crate::userspace::init::app_choice` for the kernel), so the two sides
//! meet here as they meet at a boot: through the handoff flag word alone.
//! Only the handoff read, the serial line and the app gate are stand-ins.
//! Everything is built for the tests alone; the library holds nothing.

#[cfg(test)]
#[path = "loader_bootmenu.rs"]
pub mod bootmenu;
#[cfg(test)]
#[path = "loader_handoff.rs"]
pub mod handoff;
#[cfg(test)]
#[path = "loader_menu.rs"]
pub mod menu;

#[cfg(test)]
#[path = "kernel_boot.rs"]
pub mod boot;
#[cfg(test)]
#[path = "kernel_services.rs"]
pub mod services;
#[cfg(test)]
#[path = "kernel_spawn.rs"]
pub mod spawn;
#[cfg(test)]
#[path = "kernel_sys.rs"]
pub mod sys;
#[cfg(test)]
#[path = "kernel_userspace.rs"]
pub mod userspace;

#[cfg(test)]
#[path = "tests/flag.rs"]
mod flag_tests;
