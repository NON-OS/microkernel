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

//! The lid, as the kernel's keys say it moved (KEY_LID_CLOSED and
//! KEY_LID_OPENED, its first reading among them), and what the shell asks
//! of the compositor for it. Pure, so the rule is proven on the host
//! (desktop_proofs lid_tests).
//!
//! Closing darkens the screen and nothing more: closing to lock, or to power
//! off, are the project's policy rows, and slot in as choices of `OnClose`.
//! A compositor that was not told what the lid is, a restarted one among
//! them, is told again, so a shut lid never lights up behind it.

/// What closing the lid does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OnClose {
    /// The compositor darkens every output; opening wakes them.
    Blank,
}

/// The choice until the project's rows exist.
pub const ON_CLOSE: OnClose = OnClose::Blank;

/// Whether the screen is to be dark for a lid `closed` under `on_close`.
pub fn dark(closed: bool, on_close: OnClose) -> bool {
    match on_close {
        OnClose::Blank => closed,
    }
}

/// Whether closing the lid locks the screen: the person's setting, and a
/// passphrase set to lock with.
pub fn locks(lock_on_lid: bool, offered: bool) -> bool {
    lock_on_lid && offered
}

/// Said when the lid closes, and again when it opens after it was shut,
/// so it is up when the screen comes back. NONOS has no sleep state: the
/// machine runs on the whole time with only the screen dark.
pub const STAYED_ON: &[u8] = b"Lid closed: screen off, computer still running";

/// Whether a lid key `closed` that follows the reading `before` says so: a
/// lid closing, or opening after it was shut. A lid read again as it was
/// says nothing, nor does a lid read open at boot.
pub fn says_stayed_on(before: Option<bool>, closed: bool) -> bool {
    before != Some(closed) && (closed || before == Some(true))
}

/// The lid last read, the darkness last asked for, and which compositor
/// answered for what.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LidTold {
    closed: Option<bool>,
    dark: Option<bool>,
    told: Option<(bool, u32)>,
}

impl LidTold {
    /// A lid key: the darkness it asks for, kept until a compositor has it.
    pub fn heard(&mut self, closed: bool, on_close: OnClose) -> bool {
        self.closed = Some(closed);
        let d = dark(closed, on_close);
        self.dark = Some(d);
        d
    }

    /// The lid last read, if any lid key came.
    pub fn closed(&self) -> Option<bool> {
        self.closed
    }

    /// What to tell compositor `pid`, if it does not yet have it. Nothing
    /// before the first lid key: a machine with no lid is never told one.
    pub fn due(&self, pid: u32) -> Option<bool> {
        let d = self.dark?;
        (self.told != Some((d, pid))).then_some(d)
    }

    /// Compositor `pid` answered for `dark`.
    pub fn told(&mut self, dark: bool, pid: u32) {
        self.told = Some((dark, pid));
    }
}
