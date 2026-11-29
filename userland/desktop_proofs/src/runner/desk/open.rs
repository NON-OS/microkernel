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

//! A desk made (the shell brought up on it in shell.rs).

use super::consts::CLEAR;
use super::types::Desk;
use crate::damage::DamageAccumulator;
use crate::focus::FocusModel;
use crate::scene::SceneTable;
use crate::window::WindowTable;
use crate::z_order::ZStack;

impl Desk {
    pub fn new(width: u32, height: u32) -> Desk {
        Desk {
            width,
            height,
            windows: WindowTable::new(),
            z: ZStack::new(),
            focus: FocusModel::new(),
            scene: SceneTable::new(),
            damage: DamageAccumulator::new(),
            screen: vec![0; (width * height) as usize],
            press: None,
            apps: Vec::new(),
            shell_presses: 0,
            shell: 0,
            compositor_lost: false,
            chrome: vec![CLEAR; (width * height) as usize],
            #[cfg(feature = "desktop-dock")]
            taskbar: crate::taskbar::new_taskbar_state(),
            #[cfg(feature = "desktop-dock")]
            dock: (0, 0, 0, 0),
            #[cfg(feature = "desktop-dock")]
            dock_commits: Vec::new(),
        }
    }
}
