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

//! What an install keeps of a program: which one a package starts as, and the word of the machine for it.

pub(super) mod closure;
pub(super) mod floor;
pub(super) mod program;
pub(super) mod vouch;

/// Forget what `name` starts as and the closure it runs with, when it is
/// uninstalled. True when neither record is left.
pub(super) fn forget(name: &str) -> bool {
    program::forget(name) & closure::forget(name)
}
