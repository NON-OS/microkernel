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

//! The kernel's own check of the boot aggregate, its record and its rule, as
//! the kernel compiles them: the tool measures with it, and its tests hold
//! every verdict a boot can write.

extern crate alloc;

#[path = "../../src/security/boot_aggregate/check.rs"]
pub mod check;
#[path = "../../src/security/boot_aggregate/record.rs"]
pub mod record;
#[path = "../../src/security/boot_aggregate/rule.rs"]
pub mod rule;
#[path = "../../src/security/boot_aggregate/signed.rs"]
pub mod signed;
#[path = "../../src/security/boot_aggregate/timed.rs"]
pub mod timed;
