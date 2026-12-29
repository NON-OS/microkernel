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

use super::types::{TaskbarState, TASKBAR_APP_MAX, TASKBAR_NO_ACTIVE};

pub fn new_taskbar_state() -> TaskbarState {
    TaskbarState {
        open: [false; TASKBAR_APP_MAX],
        windows: alloc::vec::Vec::new(),
        forgotten: alloc::vec::Vec::new(),
        #[cfg(feature = "desktop-dock")]
        pulse_until_ms: [0; TASKBAR_APP_MAX],
        #[cfg(feature = "desktop-dock")]
        reveal_until_ms: 0,
        active: TASKBAR_NO_ACTIVE,
        #[cfg(feature = "desktop-dock")]
        visible: true,
        #[cfg(feature = "desktop-dock")]
        full_screen: alloc::vec::Vec::new(),
        #[cfg(feature = "desktop-dock")]
        revealed: false,
        #[cfg(feature = "desktop-dock")]
        pointer_in_dock: false,
        #[cfg(feature = "desktop-dock")]
        drawn: true,
        #[cfg(feature = "desktop-dock")]
        window_open: true,
        expecting: alloc::vec::Vec::new(),
        run_window: None,
    }
}
