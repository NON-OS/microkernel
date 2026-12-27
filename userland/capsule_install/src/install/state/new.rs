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

//! The state an installer opens with: nothing read, so its first frame never
//! waits, then this boot's verdict and image, read once, and whether it runs
//! from an installed NØNOS (`read_boot`), and no disk chosen yet.

use alloc::vec::Vec;

use nonos_blk_client::{running_installed, Disk};

use super::choice::Choice;
use super::machine::State;
use super::screen::Screen;
use crate::install::source::{Boot, Image};

impl State {
    pub fn new() -> Self {
        State {
            read: false,
            screen: Screen::Welcome,
            disks: Vec::new(),
            selected: 0,
            typed: Vec::new(),
            image: None,
            boot: Boot::unread(),
            prepared: None,
            job: None,
            outcome: None,
            notice: None,
            raid: false,
            incomplete: false,
            looked: None,
            keep: None,
            choice: Choice::Erase,
            removal: None,
            installed: false,
            handover: None,
            owned: None,
            restart_refused: false,
            asking_off: false,
            off_refused: false,
        }
    }

    /// What the first frame is not drawn with, read once it is up: the
    /// verdict of this boot and the TPM, the image copied whole into memory,
    /// and whether this machine runs from an installed NØNOS, which asks the
    /// block driver and can wait on it for a long time.
    pub fn read_boot(&mut self) {
        self.boot = Boot::read();
        (self.image, self.notice) = match Image::load() {
            Ok(image) => (Some(image), None),
            Err(why) => (None, Some(why)),
        };
        self.installed = running_installed();
        self.read = true;
    }

    pub fn selected_disk(&self) -> Option<&Disk> {
        self.disks.get(self.selected)
    }
}
