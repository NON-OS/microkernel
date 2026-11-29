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

//! The two ops, on the desktop shell's endpoint (service `desktop_shell`).

/// The launchable apps, tools and installed apps, with which are open.
pub const OP_LAUNCH_LIST: u16 = 0x0014;

/// Open one, or bring it forward if it is open.
pub const OP_LAUNCH: u16 = 0x0015;
