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


/// Who sent a request, as the kernel stamped it.
///
/// `group` is the sender's process (its thread group), so any thread of the
/// app that copied counts as that app. `at_hand` says whether the sender is
/// the process holding keyboard focus, or the desktop shell; it asks the
/// window manager, so it is called only for an op that needs it.
pub struct Caller<'a> {
    pub group: u32,
    pub at_hand: &'a mut dyn FnMut() -> bool,
}
