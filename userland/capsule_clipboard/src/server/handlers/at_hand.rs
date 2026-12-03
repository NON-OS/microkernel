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


/// Whether a sender in process `sender` is at hand: the process that owns
/// the focused window (`focused`, None when no window has focus or the
/// window manager did not answer), or the desktop shell (`shell`). Process
/// 0 is nobody's.
pub fn at_hand(sender: u32, focused: Option<u32>, shell: Option<u32>) -> bool {
    sender != 0 && (focused == Some(sender) || shell == Some(sender))
}
