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

//! The lock screen and the prompts that choose its passphrase, as state
//! with no I/O: what each key does, what each answer from the keyring does,
//! and what the shell knows of the verifier. The server drives these
//! (server/lock/), the renderer draws them (render/lock/).

pub mod choose;
pub mod disk;
pub mod field;
pub mod geometry;
pub mod keys;
pub mod released;
pub mod route;
pub mod screen;
pub mod shut_rule;
pub mod unread;
pub mod veil;
pub mod verifier;
pub mod words;

pub use choose::{Choose, ChooseStep, Chosen, Purpose};
pub use disk::Disk;
pub use screen::{Asked, Checked, LockScreen, Note, Phase};
pub use veil::{Mark, Picture};
pub use verifier::{Known, Verifier};

/// The Caps Lock bit of an input event's modifiers (app_skeleton's MOD_CAPS).
pub const CAPS: u16 = 1 << 4;

/// What the screen says under the field, `said`, with Caps Lock named after
/// it while it is on: a passphrase typed with it on is typed wrong, and a
/// wrong entry is when that matters most.
pub fn with_caps(caps: bool, said: &str) -> alloc::string::String {
    match (caps, said.is_empty()) {
        (false, _) => alloc::string::String::from(said),
        (true, true) => alloc::string::String::from(words::CAPS_ON),
        (true, false) => alloc::format!("{said}. {}", words::CAPS_ON),
    }
}

/// Everything the shell holds for the lock.
#[derive(Default)]
pub struct Lock {
    pub screen: LockScreen,
    pub verifier: Verifier,
    /// The prompt that chooses or changes the passphrase, while it is up.
    pub choose: Option<Choose>,
    /// The outputs on the canvas, each with the lock's clock and field.
    pub outputs: alloc::vec::Vec<(u32, u32, u32, u32)>,
    /// Whether the layer of the lock screen is marked as one.
    pub mark: Mark,
    /// The wallpaper service runs, as looked up when the screen locked and
    /// on each tick since.
    pub picture: Picture,
    /// When the router was last told the lock (uptime ms); it is told
    /// again each second while locked, so a restarted router hears it.
    pub told_ms: i64,
    /// When the lock screen or the prompt was last let go, as an event's post time:
    /// router input posted at or before it is the lock's (released.rs).
    pub released_ns: Option<u64>,
    /// When the keyring's standing was last asked (uptime ms).
    pub standing_ms: i64,
    /// How long the record has been waited for, and the buttons offered
    /// once it is past the deadline.
    pub unread: unread::Unread,
    /// Caps Lock was on at the last key while locked: said under the field.
    pub caps: bool,
    /// The screen is locked only because the disk has not said whether a
    /// passphrase is set; it opens when the disk says none is.
    pub held_for_disk: bool,
    /// The screen locked and the keyring has not yet said it let go of the
    /// keys it opened at the last unlock (OP_LOCK_SHUT): asked again each tick.
    pub shut_due: bool,
    /// A blob written and persisted that the keyring has not yet heard is
    /// on the disk (OP_LOCK_KEPT): told again each tick until it answers.
    pub kept_due: Option<alloc::vec::Vec<u8>>,
}

impl Lock {
    /// Whether the chrome must be in the trusted band and hold every input
    /// for the lock: the lock screen, or the prompt.
    pub fn in_band(&self) -> bool {
        self.screen.covers() || self.choose.is_some()
    }

    /// Whether the wallpaper shows through the lock screen now.
    pub fn lets_through(&self) -> bool {
        self.mark.lets_through(self.screen.covers(), self.picture.there())
    }

    /// Whether locking is offered: only with a passphrase set.
    pub fn offered(&self) -> bool {
        self.verifier.known() == Known::Set
    }
}
