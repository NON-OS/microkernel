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

//! Keys typed while the router does not know which window has the focus.
//!
//! A press goes to the window the window manager names when asked. When
//! that question went unanswered in time, the key went to the window the
//! last answer named: right after a raise that was the window before it,
//! so the key was typed into a window that no longer had the focus, or
//! lost. Such keys are now held, in the order typed, until the router
//! knows the focus again, and given to the window that has it then: from
//! the window manager's own focus notice, or from an answer to a question
//! asked again. Held past HOLD_MS they are not delivered at all.
//!
//! The router hears the notice from the window manager alone: a frame from
//! any other sender is not one (`heard`).

/// The window manager's lifecycle notice (capsule_wm protocol/notify.rs):
/// its magic and length, and the kind that names the window focused now.
pub const NOTIFY_MAGIC: u32 = 0x4E57_4D56;
pub const NOTIFY_LEN: usize = 28;
pub const NOTIFY_KIND_FOCUSED: u32 = 3;

/// The most keys held at once; one more is not delivered.
pub const HOLD_MAX: usize = 32;
/// How long keys are held before they are given up.
pub const HOLD_MS: u64 = 400;
/// How often the window manager is asked again while keys are held.
pub const ASK_EVERY_MS: u64 = 50;

/// What a frame in the router's inbox is to the focus.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Heard {
    /// The window manager says this process holds the focus now (0: none).
    Focus(u32),
    /// Another notice of the window manager's, to be dropped unanswered.
    Other,
    /// Not a notice of the window manager's: a request like any other.
    NotOne,
}

/// What `frame`, from `sender`, is when the router follows the notices of
/// the window manager at `wm_pid` (0: it follows none yet).
pub fn heard(wm_pid: u32, sender: u32, frame: &[u8]) -> Heard {
    if wm_pid == 0 || sender != wm_pid || frame.len() != NOTIFY_LEN {
        return Heard::NotOne;
    }
    if word(frame, 0) != NOTIFY_MAGIC {
        return Heard::NotOne;
    }
    if word(frame, 8) == NOTIFY_KIND_FOCUSED {
        Heard::Focus(word(frame, 12))
    } else {
        Heard::Other
    }
}

fn word(frame: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([frame[at], frame[at + 1], frame[at + 2], frame[at + 3]])
}

/// What to do for the held keys now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Step {
    /// Nothing yet.
    Wait,
    /// Ask the window manager again.
    Ask,
    /// Give them to this process, which the window manager named focused
    /// (0: no window has the focus).
    Give(u32),
    /// Held too long: give them up.
    Expire,
}

/// The keys held, oldest first, since when, when the window manager was
/// last asked, and the focus it named since they were held.
#[derive(Clone, Copy, Debug)]
pub struct Held<T> {
    items: [T; HOLD_MAX],
    len: usize,
    since: u64,
    asked: u64,
    focus: Option<u32>,
}

impl<T: Copy> Held<T> {
    /// No key held; `blank` fills the unused places.
    pub const fn new(blank: T) -> Self {
        Held { items: [blank; HOLD_MAX], len: 0, since: 0, asked: 0, focus: None }
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Hold `key`, typed at `now` with the focus not known: false when
    /// HOLD_MAX are held already, and it is not held.
    pub fn hold(&mut self, key: T, now: u64) -> bool {
        if self.len == HOLD_MAX {
            return false;
        }
        if self.len == 0 {
            (self.since, self.asked, self.focus) = (now, now, None);
        }
        self.items[self.len] = key;
        self.len += 1;
        true
    }

    /// The window manager named `pid` focused while keys are held.
    pub fn heard(&mut self, pid: u32) {
        if self.len != 0 {
            self.focus = Some(pid);
        }
    }

    /// The window manager was asked at `now` and did not answer.
    pub fn asked(&mut self, now: u64) {
        self.asked = now;
    }

    /// How long the oldest held key has waited at `now`.
    pub fn waited(&self, now: u64) -> u64 {
        now.saturating_sub(self.since)
    }

    pub fn step(&self, now: u64) -> Step {
        if self.len == 0 {
            return Step::Wait;
        }
        if let Some(pid) = self.focus {
            return Step::Give(pid);
        }
        if self.waited(now) >= HOLD_MS {
            return Step::Expire;
        }
        if now.saturating_sub(self.asked) >= ASK_EVERY_MS {
            return Step::Ask;
        }
        Step::Wait
    }

    /// The held keys, oldest first, and none held after.
    pub fn take(&mut self) -> ([T; HOLD_MAX], usize) {
        let out = (self.items, self.len);
        (self.len, self.focus) = (0, None);
        out
    }
}

/// How held keys ended, for the line that names it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ended {
    /// Given to the focus the window manager named, after `ms`.
    Given { keys: usize, ms: u64 },
    /// Not delivered: the focus was not known in HOLD_MS.
    Dropped { keys: usize },
}

/// The serial line for `ended`: how many keys and what became of them,
/// never which keys they were.
pub fn line(ended: Ended, out: &mut [u8; 96]) -> usize {
    let mut w = Writer { out, at: 0 };
    w.put(b"[INPUT] focus not answered: ");
    match ended {
        Ended::Given { keys, ms } => {
            w.num(keys as u64);
            w.put(b" keys held ");
            w.num(ms);
            w.put(b" ms, given to the window focused then\n");
        }
        Ended::Dropped { keys } => {
            w.num(keys as u64);
            w.put(b" keys not delivered\n");
        }
    }
    w.at
}

struct Writer<'a> {
    out: &'a mut [u8; 96],
    at: usize,
}

impl Writer<'_> {
    fn put(&mut self, bytes: &[u8]) {
        let n = bytes.len().min(self.out.len() - self.at);
        self.out[self.at..self.at + n].copy_from_slice(&bytes[..n]);
        self.at += n;
    }

    fn num(&mut self, mut v: u64) {
        let mut digits = [0u8; 20];
        let mut i = digits.len();
        loop {
            i -= 1;
            digits[i] = b'0' + (v % 10) as u8;
            v /= 10;
            if v == 0 {
                break;
            }
        }
        let tail = digits;
        self.put(&tail[i..]);
    }
}
