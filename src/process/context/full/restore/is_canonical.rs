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

//! Whether an address is canonical: in the user half or the kernel half,
//! never in the hole between.

use super::super::definition::Context;
use super::consts::{KERNEL_SPACE_MIN, USER_SPACE_MAX};

impl Context {
    pub(super) fn is_canonical(addr: u64) -> bool {
        addr <= USER_SPACE_MAX || addr >= KERNEL_SPACE_MIN
    }
}
