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

//! The loader's own boot entry, its pure parts as the loader builds them.

#[path = "../../src/boot_entry/boot_order.rs"]
pub mod boot_order;
#[path = "../../src/boot_entry/kept.rs"]
pub mod kept;
#[path = "../../src/boot_entry/load_option.rs"]
pub mod load_option;
#[path = "../../src/boot_entry/own_rule.rs"]
pub mod own_rule;
#[path = "../../src/boot_entry/record.rs"]
pub mod record;
