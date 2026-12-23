// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

//! Kernel setup as the screens see it: sections of rows, each with a value,
//! its help, and the reason when it is locked. The model behind it (what
//! the options are, where choices are kept and how they are sealed) plugs
//! in through `Source`; this side only moves a cursor and asks the source
//! to step a value, and never asks for a locked row.

/// What kind of line a row is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Something to choose, or fixed with its reason.
    Option,
    /// What this boot read, with nothing to choose.
    Read,
    /// What this boot checked, and whether it held.
    Checked(bool),
}

/// One option as a screen shows it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Row<'a> {
    pub name: &'a [u8],
    pub value: &'a [u8],
    /// What `value` means, and no other value of the row.
    pub help: &'a [u8],
    /// Why the row cannot change here (fixed by the seal, release only,
    /// forced by the hardware); None when it can.
    pub lock: Option<&'a [u8]>,
    pub kind: Kind,
    /// The value differs from the one kept for this machine.
    pub changed: bool,
}

/// The options and their values.
pub trait Source {
    fn sections(&self) -> usize;
    fn section(&self, s: usize) -> &[u8];
    fn rows(&self, s: usize) -> usize;
    fn row(&self, s: usize, r: usize) -> Row<'_>;
    /// Step the value of row `r` of section `s` forward or back. Only ever
    /// called for a row with no lock; false when the source refuses.
    fn step(&mut self, s: usize, r: usize, forward: bool) -> bool;
}

/// A key the setup screens act on.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Key {
    Up,
    Down,
    /// Step the value back or forward.
    Left,
    Right,
    NextSection,
    PrevSection,
}

/// What a key did.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Done {
    Moved,
    Stepped,
    /// The row is locked; the reason is the lock of the row.
    Locked,
    /// The source refused the step.
    Refused,
    Nothing,
}

/// Where the person is: a section and a row in it.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Cursor {
    pub section: usize,
    pub row: usize,
}

impl Cursor {
    /// Act on `key`. A step goes to the source only for a row with no lock.
    pub fn apply(&mut self, src: &mut impl Source, key: Key) -> Done {
        let sections = src.sections();
        if sections == 0 {
            return Done::Nothing;
        }
        self.section = self.section.min(sections - 1);
        let rows = src.rows(self.section);
        match key {
            Key::NextSection | Key::PrevSection => {
                let fwd = key == Key::NextSection;
                self.section = if fwd {
                    (self.section + 1) % sections
                } else {
                    (self.section + sections - 1) % sections
                };
                self.row = 0;
                Done::Moved
            }
            Key::Up | Key::Down if rows > 0 => {
                self.row = if key == Key::Down {
                    (self.row + 1) % rows
                } else {
                    (self.row + rows - 1) % rows
                };
                Done::Moved
            }
            Key::Left | Key::Right if self.row < rows => {
                if src.row(self.section, self.row).lock.is_some() {
                    return Done::Locked;
                }
                if src.step(self.section, self.row, key == Key::Right) {
                    Done::Stepped
                } else {
                    Done::Refused
                }
            }
            _ => Done::Nothing,
        }
    }

    /// Whether the section the cursor is in has a value that can change here.
    pub fn can_change(&self, src: &impl Source) -> bool {
        (0..src.rows(self.section)).any(|r| src.row(self.section, r).lock.is_none())
    }

    /// How many rows of every section differ from the kept values.
    pub fn changes(src: &impl Source) -> usize {
        (0..src.sections())
            .map(|s| (0..src.rows(s)).filter(|&r| src.row(s, r).changed).count())
            .sum()
    }
}
