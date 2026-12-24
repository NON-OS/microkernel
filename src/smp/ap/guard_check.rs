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
//! Whether an AP may go on with the stack guards it armed.

/// True when an AP armed every guard its stacks carry. One short leaves a
/// stack whose overflow reaches the stack below it, so the AP does not go
/// on (`bring_up_late::finish`).
pub(super) const fn fully_guarded(armed: usize, want: usize) -> bool {
    armed == want
}
