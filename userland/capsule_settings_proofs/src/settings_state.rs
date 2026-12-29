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

use nonos_toolkit::design::scale::scale;

use super::manifest::HEIGHT;
use super::section::{Section, SECTION_COUNT};
use super::ui::target::Target;

// The Power page's battery reading and words, pure.
#[path = "../../capsule_settings/src/settings/state/power.rs"]
pub mod power;
#[path = "../../capsule_settings/src/settings/state/power_radio.rs"]
pub mod power_radio;

// A stored value as the panel holds it, which a read hands back.
pub use crate::text::cache;

// A scanned network, as the Wi-Fi client keeps it, mounted under `wifi`.
pub use crate::wifi::network;

use network::ScanNetwork;

/// How many networks a scan keeps, as the capsule's limits have it.
pub const WIFI_NET_MAX: usize = 16;

/// The page on show, its scroll, the size of the window, the lists' lengths and
/// whether the address row shows, which is all the walk and the hit tests
/// read; and the hover, so a proof can show that setting it moves nothing.
pub struct State {
    pub section: Section,
    pub scroll_px: [u32; SECTION_COUNT],
    pub search: Search,
    pub win_w: u32,
    pub win_h: u32,
    pub wifi_networks: [ScanNetwork; WIFI_NET_MAX],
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

/// The saved networks, as `WifiExtra` keeps them; no link, which the host
/// has no radio to make, so no network reads as joined.
#[derive(Default)]
pub struct Wifi {
    pub saved: [ScanNetwork; 4],
    pub saved_count: usize,
}

impl Wifi {
    pub fn joined(&self) -> Option<&[u8]> {
        None
    }

    pub fn is_saved(&self, ssid: &[u8]) -> bool {
        self.saved[..self.saved_count].iter().any(|n| n.ssid() == ssid)
    }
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
    /// The page of Section `section`, `win_w` wide and as tall as the panel
    /// opens at the scale, nothing scrolled, found or saved, and nothing under
    /// the pointer.
    pub fn page(section: Section, win_w: u32) -> State {
        let (scroll_px, hover) = ([0; SECTION_COUNT], Target::None);
        let (search, wifi, wifi_diag, bt, sent) = Default::default();
        let (wifi_networks, wifi_network_count) = ([ScanNetwork::EMPTY; WIFI_NET_MAX], 0);
        State {
            section,
            scroll_px,
            search,
            win_w,
            win_h: scale().px(HEIGHT),
            wifi_networks,
            wifi_network_count,
            wifi,
            wifi_diag,
            bt,
            sent,
            hover,
        }
    }
}
