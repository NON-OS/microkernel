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

//! The parts of the state of the panel its geometry reads, standing in for the
//! capsule `State`, which holds syscall handles the host does not have.

use super::section::{Section, SECTION_COUNT};
use super::ui::target::Target;

// The Power page's battery reading and words, pure.
#[path = "../../capsule_settings/src/settings/state/power.rs"]
pub mod power;

/// The page on show, its scroll, the width of the window, the lists' lengths and
/// whether the address row shows, which is all the walk and the hit tests
/// read; and the hover, so a proof can show that setting it moves nothing.
pub struct State {
    pub section: Section,
    pub scroll_px: [u32; SECTION_COUNT],
    pub search: Search,
    pub win_w: u32,
    pub wifi_network_count: usize,
    pub wifi: Wifi,
    pub wifi_diag: WifiDiag,
    pub bt: Bt,
    pub sent: Sent,
    pub hover: Target,
}

/// The search results' scroll, as `Search` keeps it.
#[derive(Default)]
pub struct Search {
    pub scroll: u32,
}

/// The saved networks' count, as `WifiExtra` keeps it.
#[derive(Default)]
pub struct Wifi {
    pub saved_count: usize,
}

/// Where the address of the wired card came from, as `WifiDiag` keeps it.
#[derive(Default)]
pub struct WifiDiag {
    pub station: Option<u32>,
}

/// The bonded devices' count, as the Bluetooth `Panel` keeps it.
#[derive(Default)]
pub struct Bt {
    pub bond_count: usize,
}

/// The destinations held and the number dropped, as `state::sent::Sent`
/// keeps them.
#[derive(Default)]
pub struct Sent {
    pub count: usize,
    pub dropped: u32,
}

impl State {
    /// The page of Section `section`, `win_w` wide, nothing scrolled, found or
    /// saved, and nothing under the pointer.
    pub fn page(section: Section, win_w: u32) -> State {
        let (scroll_px, hover) = ([0; SECTION_COUNT], Target::None);
        let (search, wifi, wifi_diag, bt, sent) = Default::default();
        let wifi_network_count = 0;
        State {
            section,
            scroll_px,
            search,
            win_w,
            wifi_network_count,
            wifi,
            wifi_diag,
            bt,
            sent,
            hover,
        }
    }
}
