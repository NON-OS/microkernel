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

//! `Context::is_user_space_addr`: true for addresses at or below
//! `USER_SPACE_MAX`.

use super::super::definition::Context;
use super::consts::USER_SPACE_MAX;

impl Context {
    #[inline]
    pub(super) fn is_user_space_addr(addr: u64) -> bool {
        addr <= USER_SPACE_MAX
    }
}
