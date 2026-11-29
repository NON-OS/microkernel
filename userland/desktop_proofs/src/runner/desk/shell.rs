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

//! The desktop shell brought up on a desk: with its dock, a popup window over
//! the dock so the window manager knows it is there; with none, no window.

#[cfg(feature = "desktop-dock")]
use super::consts::DOCK_WINDOW_ID;
use super::consts::{SHELL_CHROME_Z, SHELL_LAYER_Z};
use super::types::Desk;
#[cfg(feature = "desktop-dock")]
use crate::geometry::Rect;
#[cfg(feature = "desktop-dock")]
use crate::window::{Kind, Visibility, Window};

impl Desk {
    /// The desktop shell as it primes: its desk, a full-screen layer in the
    /// band under application windows (DESK_Z); its chrome in the band over
    /// them (CHROME_Z), modelled here by the one part of it that is opaque
    /// while no menu is open, the dock; and a popup window over the dock so
    /// the window manager knows the dock is there.
    #[cfg(feature = "desktop-dock")]
    pub fn open_shell(&mut self, pid: u32, dock: (u32, u32, u32, u32)) {
        self.shell = pid;
        self.submit_band(pid, 0, 0, self.width, self.height, SHELL_LAYER_Z);
        self.submit_band(pid, 0, 0, self.width, self.height, SHELL_CHROME_Z);
        self.dock = dock;
        self.paint_dock();
        let window = Window {
            owner_pid: pid,
            window_id: DOCK_WINDOW_ID,
            rect: Rect { x: dock.0, y: dock.1, width: dock.2, height: dock.3 },
            kind: Kind::Popup,
            visibility: Visibility::Visible,
            z: self.z.allocate(),
            in_use: true,
            full_screen: false,
            parent: 0,
            grab: false,
        };
        self.windows.insert(window).expect("room for the dock");
        self.frame();
    }

    /// The desktop shell as it primes with no dock: its desk under the
    /// application windows and its chrome over them, both clear at the foot
    /// of the screen, and no window of its own with the window manager.
    #[cfg(not(feature = "desktop-dock"))]
    pub fn open_shell(&mut self, pid: u32) {
        self.shell = pid;
        self.submit_band(pid, 0, 0, self.width, self.height, SHELL_LAYER_Z);
        self.submit_band(pid, 0, 0, self.width, self.height, SHELL_CHROME_Z);
        self.frame();
    }
}
