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

//! CLINT software IPIs on the installed CLINT: send, clear and test pending
//! for a hart.

use super::state::current_clint;

pub fn send_ipi(hart: usize) {
    current_clint().send_ipi(hart);
}

pub fn clear_ipi(hart: usize) {
    current_clint().clear_ipi(hart);
}

pub fn is_ipi_pending(hart: usize) -> bool {
    current_clint().is_ipi_pending(hart)
}
