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

//! Which bar icon a tooltip is for, and its words: the line a screen reader
//! gives that icon (spoken.rs), so what a person reads over the icon and
//! what they hear are one sentence.

use super::reading::{Ac, Battery, TimeLeft};
use super::spoken::{battery_spoken, net_spoken, SPOKEN_MAX};

/// A bar icon with a tooltip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarIcon {
    Battery,
    /// The speaker, whose words are the volume notice's (render/topbar/tip.rs).
    Sound,
    Net,
}

/// The words of `icon`'s tooltip into `buf`, with the network up or not and
/// with no internet past it or not, and the battery, the charger and the
/// time left as read; their length.
pub fn tip(
    icon: BarIcon,
    (online, no_internet): (bool, bool),
    (b, ac, t): (Battery, Ac, TimeLeft),
    buf: &mut [u8; SPOKEN_MAX],
) -> usize {
    match icon {
        BarIcon::Battery => battery_spoken(b, ac, t, buf),
        // Said from the volume in force, which this does not hold.
        BarIcon::Sound => 0,
        BarIcon::Net => {
            let words = net_spoken(online, no_internet);
            buf[..words.len()].copy_from_slice(words);
            words.len()
        }
    }
}
