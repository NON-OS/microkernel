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

//! What a key or a passing moment does in kernel setup, with no firmware and
//! nothing drawn: moving, changing, undoing, the list before a save, the
//! fifteen seconds a new resolution has to be kept, and the countdown that
//! lets a machine nobody is at start by itself.
//!
//! A key held down, or pressed before a page was there to read, confirms
//! nothing on it: Enter and F10 count once no key came for `SETTLE_MS`. Time
//! comes in as the milliseconds that passed.

use super::model::Model;
use crate::display::tui::setup::{Cursor, Done, Key as Move};
use crate::handoff::types::setup::MODE;

/// Longer than a keyboard waits before it repeats a held key, which is half
/// a second, so a held key never lets a page settle.
pub const SETTLE_MS: u32 = 700;
/// How long setup waits for a first key when it opened by itself.
pub const OPEN_S: u32 = 10;
/// How long a new resolution has to be kept before it goes back.
pub const MODE_S: u32 = 15;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Move(Move),
    Enter,
    Esc,
    Save,
    Undo,
    Other,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Options,
    /// Every change, before it is saved.
    Review,
    /// A new resolution is on screen; without Enter it returns to `back`.
    /// `undone`: an undo brought it, so going back is a change of its own.
    KeepMode {
        back: u8,
        undone: bool,
    },
}

/// What the caller has to do.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    Nothing,
    Draw,
    /// Set the display to this value of `MODE`, then draw.
    SetMode(u8),
    /// Save the values and start.
    Save,
    /// Start with the values as they are, saving nothing. The display may
    /// still stand at a resolution that was let go.
    Start,
}

/// Whether the person has let go of the keys since a page came up.
#[derive(Clone, Copy)]
pub struct Settle(u32);

impl Default for Settle {
    fn default() -> Self {
        Self::new()
    }
}

impl Settle {
    pub const fn new() -> Self {
        Self(SETTLE_MS)
    }

    /// `ms` passed and no key came.
    pub fn pass(&mut self, ms: u32) {
        self.0 = self.0.saturating_sub(ms);
    }

    /// A key came. Whether the page had settled before it.
    pub fn key(&mut self) -> bool {
        let settled = self.0 == 0;
        if !settled {
            self.0 = SETTLE_MS;
        }
        settled
    }
}

pub struct Flow {
    pub at: Cursor,
    pub page: Page,
    /// Milliseconds left before setup, or a resolution, decides by itself.
    left: Option<u32>,
    settle: Settle,
    /// The page changed and what was typed before is still to be dropped.
    fresh: bool,
    /// Why the last key did nothing, for the screen.
    pub note: &'static [u8],
}

impl Flow {
    /// `by_itself`: no person asked for setup, so it waits a short while.
    pub fn new(by_itself: bool) -> Self {
        Self {
            at: Cursor::default(),
            page: Page::Options,
            left: by_itself.then_some(OPEN_S * 1000),
            settle: Settle::new(),
            fresh: true,
            note: b"",
        }
    }

    /// The options with one message under them for `seconds`.
    pub fn telling(note: &'static [u8], seconds: u32) -> Self {
        Self { left: Some(seconds * 1000), note, ..Self::new(false) }
    }

    /// Whole seconds left on the screen now, when it is counting.
    pub fn seconds(&self) -> Option<u32> {
        self.left.map(|ms| ms.div_ceil(1000))
    }

    /// Whether a page came up since the last ask. The caller has drawn it by
    /// now: it drops the keys typed before and starts its clock again.
    pub fn came_up(&mut self) -> bool {
        core::mem::take(&mut self.fresh)
    }

    /// `ms` passed, and then `key` came, or none.
    pub fn step(&mut self, m: &mut Model, key: Option<Key>, ms: u32) -> Act {
        let timed = self.pass(m, ms);
        let Some(key) = key else {
            self.settle.pass(ms);
            return timed;
        };
        /* The time was up before the key. */
        if !matches!(timed, Act::Nothing | Act::Draw) {
            return timed;
        }
        match self.key(m, key) {
            Act::Nothing => timed,
            act => act,
        }
    }

    fn pass(&mut self, m: &mut Model, ms: u32) -> Act {
        let Some(left) = self.left else { return Act::Nothing };
        if left > ms {
            let shown = self.seconds();
            self.left = Some(left - ms);
            return if self.seconds() == shown { Act::Nothing } else { Act::Draw };
        }
        self.left = None;
        match self.page {
            Page::KeepMode { back, undone } => self.revert(m, back, undone),
            _ => Act::Start,
        }
    }

    fn key(&mut self, m: &mut Model, key: Key) -> Act {
        let settled = self.settle.key();
        self.note = b"";
        match self.page {
            Page::Options => {
                self.left = None;
                if !settled && confirms(m, key) {
                    return Act::Draw;
                }
                self.options(m, key)
            }
            Page::Review => match key {
                Key::Enter | Key::Save if settled => Act::Save,
                Key::Esc => self.show(Page::Options),
                _ => Act::Nothing,
            },
            Page::KeepMode { back, undone } => match key {
                Key::Enter if settled => {
                    self.left = None;
                    self.show(Page::Options)
                }
                Key::Esc => self.revert(m, back, undone),
                _ => Act::Nothing,
            },
        }
    }

    fn show(&mut self, page: Page) -> Act {
        self.page = page;
        self.settle = Settle::new();
        self.fresh = true;
        Act::Draw
    }

    fn options(&mut self, m: &mut Model, key: Key) -> Act {
        let step = match key {
            Key::Move(k) => k,
            Key::Enter => Move::Right,
            Key::Save if m.changes().is_empty() => return Act::Save,
            Key::Save => return self.show(Page::Review),
            Key::Esc => {
                m.discard();
                return Act::Start;
            }
            Key::Undo => {
                let was = m.effective()[MODE];
                if m.undo().is_none() {
                    self.note = b"Nothing to undo";
                }
                return self.moved(m, was, true);
            }
            Key::Other => return Act::Draw,
        };
        let was = m.effective()[MODE];
        match self.at.apply(m, step) {
            Done::Locked => self.note = b"Locked",
            Done::Refused => self.note = b"This is the only value here",
            _ => {}
        }
        self.moved(m, was, false)
    }

    /// After a change: a new resolution is tried first, and asks to be kept.
    fn moved(&mut self, m: &Model, was: u8, undone: bool) -> Act {
        let now = m.effective()[MODE];
        if now == was {
            return Act::Draw;
        }
        self.show(Page::KeepMode { back: was, undone });
        self.left = Some(MODE_S * 1000);
        Act::SetMode(now)
    }

    /// The display went back, or never changed: the value follows it.
    fn revert(&mut self, m: &mut Model, back: u8, undone: bool) -> Act {
        self.close(m, back, undone, b"The resolution went back");
        Act::SetMode(back)
    }

    fn close(&mut self, m: &mut Model, back: u8, undone: bool, note: &'static [u8]) {
        self.left = None;
        if undone {
            m.put(MODE, back);
        } else {
            m.undo();
        }
        self.show(Page::Options);
        self.note = note;
    }

    /// The firmware refused the resolution it offered.
    pub fn mode_refused(&mut self, m: &mut Model) {
        if let Page::KeepMode { back, undone } = self.page {
            self.close(m, back, undone, b"The firmware refused that resolution");
        }
    }
}

/// The keys of the options that wait for the page to settle: those that
/// change a value or save, and an Esc that would drop changes.
fn confirms(m: &Model, key: Key) -> bool {
    match key {
        Key::Enter | Key::Save => true,
        Key::Esc => !m.changes().is_empty(),
        _ => false,
    }
}
