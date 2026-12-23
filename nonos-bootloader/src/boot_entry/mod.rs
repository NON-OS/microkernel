// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! The entry of the loader in the boot options of the firmware (place.rs), built
//! from pure parts the host proofs test as they are: the load option, the
//! boot order, the rule for which option is the loader and the record
//! of the path it placed.

pub mod boot_order;
pub mod kept;
pub mod load_option;
mod look;
mod menu_next;
mod own_path;
pub mod own_rule;
mod place;
pub mod record;
mod vars;

pub use look::{look, write_look};
pub use menu_next::{menu_next, write_menu_next};
pub use place::place_own_entry;
pub use vars::{dma_consent, write_dma_consent, Own, EMULATION_CONSENT, NONOS_VENDOR};
