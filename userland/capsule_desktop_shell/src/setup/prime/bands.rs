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

//! The two bands the surfaces of the shell are placed in.

/// The band of the desk: over the wallpaper (0), under every application
/// window (2).
pub const DESK_Z: u32 = 1;

/// The band of the chrome: over every application window, under the boot splash
/// (4_000_000), which covers the whole screen while the system starts.
///
/// The shell holds a surface here as well as in the band of the desk: with only
/// the desk, its menus, the Launchpad, the right-click menu, toasts and
/// consent dialogs would draw under any window open where they opened, though
/// their clicks were meant for them. The compositor keeps one layer per
/// process and band, so the shell holds both without anything new granted.
pub const CHROME_Z: u32 = 3_000_000;
