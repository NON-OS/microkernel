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

//! What the shell last read of the system: whether the network was up, the
//! clock's format and zone, when the policy store may next be asked, and
//! what the compositor was told of the displays it keeps and of the lid.

pub struct Readings {
    /// Whether the DHCP client held an address at the last tick: the menu
    /// bar's network glyph, and the edge the "network connected" toast is on.
    pub net_was_online: bool,
    /// Bound, but net_core judged nothing past the network answers
    /// (state/indicators/net_reach.rs).
    pub net_no_internet: bool,
    pub clock_24h: bool,
    // Whole hours east of UTC, from the Timezone setting.
    pub tz_hours: i8,
    /// When the tick may next read the policy store, after one went
    /// unanswered (state/quiet_gap.rs).
    pub policy_gap: crate::state::quiet_gap::QuietGap,
    /// What the compositor was told of the displays the store keeps.
    pub displays: crate::state::display_told::Replay,
    /// What the lid asks of the screen, and which compositor has it.
    pub lid: crate::state::lid::LidTold,
    /// Whether the compositor's frame trace was last turned on.
    pub frame_trace: bool,
    /// The network and battery the held log last said (server/runner/say_status.rs).
    pub status_said: Option<crate::state::indicators::battery::StatusSaid>,
    /// Whether the desktop follows the canvas to a new size now
    /// (server/canvas.rs).
    pub canvas: crate::state::canvas_follow::CanvasFollow,
    /// Whether the machine was hot at the last tick (heat_text.rs).
    pub was_hot: Option<bool>,
    /// The outputs on a safe mode at the last answer (display_safe.rs).
    pub was_safe: Option<u32>,
    /// The headphone jack the audio service last reported
    /// (server/jack_follow.rs), and when it may next be asked.
    pub jack: crate::state::volume::JackWatch,
    pub jack_gap: crate::state::quiet_gap::QuietGap,
    /// The bar's speaker as the audio service last answered: the master
    /// volume while the output plays, or why nothing does; None while the
    /// service is not answering. The service keeps the volume in memory, so
    /// it is full again at every boot.
    pub sound: Option<crate::state::volume::Speaker>,
}

impl Default for Readings {
    fn default() -> Self {
        Self::new()
    }
}

impl Readings {
    pub fn new() -> Self {
        Readings {
            net_was_online: false,
            net_no_internet: false,
            clock_24h: true,
            tz_hours: 0,
            policy_gap: crate::state::quiet_gap::QuietGap::new(),
            displays: crate::state::display_told::Replay::default(),
            lid: crate::state::lid::LidTold::default(),
            frame_trace: false,
            status_said: None,
            canvas: crate::state::canvas_follow::CanvasFollow::default(),
            was_hot: None,
            was_safe: None,
            jack: crate::state::volume::JackWatch::new(),
            jack_gap: crate::state::quiet_gap::QuietGap::new(),
            sound: None,
        }
    }
}
