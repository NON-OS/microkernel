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

//! When the shell subscribes to the notices of the window manager again.
//! The window manager keeps its subscribers in memory only, so one that
//! init started again after it ended knows none: the shell subscribes
//! again whenever the registry names a window manager other than the one
//! it subscribed to.

/// Whether the subscription the shell holds with the window manager of
/// pid `subscribed` is lost to the one the registry names now, `registered`;
/// 0 for none known.
pub fn lost(subscribed: u32, registered: u32) -> bool {
    subscribed != 0 && registered != 0 && registered != subscribed
}
