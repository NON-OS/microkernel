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
mod assemble;
mod bring_up;
mod claim;
mod driver;
mod intel_ports;
pub(crate) mod intel_ports_plan;
mod irq_bind;
pub(crate) mod layout;
mod marker;
mod mmio_map;
mod pci;
mod require_window;
mod revive;
pub(crate) mod revive_budget;
mod sequence;
mod take_over;
mod teardown;
pub mod waiting;
pub use driver::Driver;
pub use sequence::run;
