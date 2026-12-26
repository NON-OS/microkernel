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

//! When the lock screen lets the wallpaper show through.
//!
//! The compositor draws nothing under a layer marked as the lock screen but
//! the picture of the wallpaper service. The lock screen is let through only
//! while the compositor has said that its layer is so marked; until then,
//! and whenever that is not known, its ground is opaque, as it is with no
//! picture to show. The mark is asked for once the lock screen is in the
//! trusted band and taken off only once it no longer covers, which a right
//! passphrase alone brings about (screen.rs).

/// What the shell knows of the mark on its layer in the trusted band.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mark {
    /// Not marked.
    #[default]
    Off,
    /// The compositor said it is marked.
    On,
    /// A change was asked for and not answered: it may be either.
    Unsure,
}

impl Mark {
    /// The mark to ask for at this moment, if any: `covers`, the lock screen is up and
    /// `up`, its layer is in the trusted band. Out of the band there is
    /// nothing to mark.
    pub fn ask(self, covers: bool, up: bool) -> Option<bool> {
        let wanted = if covers { Mark::On } else { Mark::Off };
        (up && self != wanted).then_some(covers)
    }

    /// `asked` was answered taken, or was not.
    pub fn answered(asked: bool, taken: bool) -> Mark {
        match (taken, asked) {
            (false, _) => Mark::Unsure,
            (true, true) => Mark::On,
            (true, false) => Mark::Off,
        }
    }

    /// Whether the picture shows through: the lock screen covers, its layer
    /// is known to be marked, and the wallpaper service runs (`picture`).
    pub fn lets_through(self, covers: bool, picture: bool) -> bool {
        covers && picture && self == Mark::On
    }
}

/// Whether the wallpaper service runs, as last looked up.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Picture(bool);

impl Picture {
    /// The service looked up again: `port` is its port, 0 when it does not
    /// run. True when that changed, and the lock screen is to be drawn again.
    pub fn look(&mut self, port: u32) -> bool {
        core::mem::replace(&mut self.0, port != 0) != self.0
    }

    pub fn there(self) -> bool {
        self.0
    }
}

/// How much of the ground of the lock screen is laid over the picture, of
/// 255. Nothing is read off the picture: the clock and the field are on a
/// card of the ground itself (geometry.rs).
pub const VEIL: u8 = 96;

/// The ground of the lock screen: `bg`, opaque or as a veil.
pub fn ground(bg: u32, through: bool) -> u32 {
    let [_, r, g, b] = bg.to_be_bytes();
    let alpha = if through { VEIL } else { u8::MAX };
    u32::from_be_bytes([alpha, r, g, b])
}
