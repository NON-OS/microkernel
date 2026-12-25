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

//! The platform layer through the real interpreter: the _INI walk, \_PIC,
//! _OSC, the inventory, _PRT and PCI paths.

mod bus_range_tests;
mod ini_tests;
mod inventory_tests;
mod osc_claim_tests;
mod osc_dsm_hostile_tests;
mod osc_sweep_gen;
mod osc_sweep_tests;
mod osc_tests;
mod pci_tests;
mod pic_tests;
mod prt_fixture_tests;
mod prt_tests;
mod pxm_tests;
pub(crate) mod run;
mod sta_hostile_tests;
