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

//! Kernel setup as it is being edited: the values kept for this machine, the
//! values on screen, and every change in order, so each can be undone and
//! all can be listed before they are saved. It answers the setup view
//! (display/tui/setup.rs) and touches no firmware.

extern crate alloc;
use alloc::vec::Vec;

use super::facts::Facts;
use super::machine::{Machine, Values};
use super::saved::Keeping;
use super::table::{line_of, Kind, Line, DMA, MODES, SECTIONS, SLOTS};
use crate::display::tui::setup::{self as tui, Row, Source};
use crate::handoff::types::setup::{self as rec, Choices, CHOICES};

/// One change not saved yet, in the words of the table.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Change<'a> {
    pub label: &'a [u8],
    pub from: &'a [u8],
    pub to: &'a [u8],
}

pub struct Model {
    pub machine: Machine,
    /// What a save comes to on this machine: the least, until it was asked.
    pub keeping: Keeping,
    facts: Facts,
    kept: Values,
    now: Values,
    history: Vec<(usize, u8)>,
    native: ([u8; 24], usize),
}

/// The choices of the record, then those kept beside it.
pub fn values_of(record: &Choices, beside: [u8; SLOTS - CHOICES]) -> Values {
    let mut v = [0u8; SLOTS];
    v[..CHOICES].copy_from_slice(record.bytes());
    v[CHOICES..].copy_from_slice(&beside.map(|b| b.min(1)));
    v
}

impl Model {
    pub fn new(machine: Machine, facts: Facts, kept: Values) -> Self {
        Self {
            machine,
            keeping: Keeping::ThisStart,
            facts,
            kept,
            now: kept,
            history: Vec::new(),
            native: native(machine.native),
        }
    }

    /// The values as edited, before any lock.
    pub fn values(&self) -> &Values {
        &self.now
    }

    pub fn kept(&self) -> &Values {
        &self.kept
    }

    /// What this boot runs with.
    pub fn effective(&self) -> Values {
        self.machine.effective(&self.now)
    }

    /// The record of `v`. Every value came from the table, whose lengths are
    /// the limits of the record, so a refusal here falls back to defaults.
    pub fn record(v: &Values) -> Choices {
        let mut raw = [0u8; CHOICES];
        raw.copy_from_slice(&v[..CHOICES]);
        Choices::new(raw).unwrap_or(rec::DEFAULTS)
    }

    /// The word of `value`, and what it means.
    fn words(&self, line: &'static Line, value: u8) -> (&[u8], &'static [u8]) {
        let slot = match line.kind {
            Kind::Choice(s) => s,
            Kind::Fact(f) => return (self.facts.word(f), line.help),
        };
        let (word, means) = line.values.get(value as usize).copied().unwrap_or((b"", b""));
        if slot == rec::MODE && !self.machine.has_display() {
            return (b"Text", b"The start screens are lines of text.");
        }
        if slot == rec::MODE && value == 0 && self.native.1 > 0 {
            return (&self.native.0[..self.native.1], means);
        }
        if slot == rec::POLICY && value == 0 && self.machine.raised {
            return (word, b"From the next start on. This start keeps the checks of Hardened.");
        }
        /* The kernel turns to the consent only when no unit is in service. */
        if slot == DMA && value == 1 && self.machine.iommu {
            return (
                b"Off if the IOMMU cannot be used",
                b"Without the IOMMU of this machine, one disk and one display reach all memory.",
            );
        }
        /* A hardened build starts its Hardened entry (bootmenu/keys.rs). */
        if slot == rec::ENTRY && value == 0 && self.machine.hardened_build {
            return (b"Hardened", b"Hardened starts when no key is pressed.");
        }
        (word, means)
    }

    /// The slot under a section and row, when it is a choice.
    pub fn slot(s: usize, r: usize) -> Option<usize> {
        match SECTIONS.get(s)?.lines.get(r)?.kind {
            Kind::Choice(slot) => Some(slot),
            Kind::Fact(_) => None,
        }
    }

    /// Put `slot` at `value` and remember what it was.
    pub(super) fn put(&mut self, slot: usize, value: u8) {
        self.history.push((slot, self.now[slot]));
        self.now[slot] = value;
    }

    /// Take back the last change; the slot it was in.
    pub fn undo(&mut self) -> Option<usize> {
        let (slot, was) = self.history.pop()?;
        self.now[slot] = was;
        Some(slot)
    }

    /// Every value back to what is kept.
    pub fn discard(&mut self) {
        self.now = self.kept;
        self.history.clear();
    }

    /// The values on screen are now the kept ones.
    pub fn saved(&mut self) {
        self.kept = self.now;
        self.history.clear();
    }

    pub fn changes(&self) -> Vec<Change<'_>> {
        (0..SLOTS)
            .filter(|&s| self.now[s] != self.kept[s])
            .filter_map(|s| line_of(s).map(|l| (s, l)))
            .map(|(s, l)| Change {
                label: l.label,
                from: self.words(l, self.kept[s]).0,
                to: self.words(l, self.now[s]).0,
            })
            .collect()
    }
}

impl Source for Model {
    fn sections(&self) -> usize {
        SECTIONS.len()
    }

    fn section(&self, s: usize) -> &[u8] {
        SECTIONS[s].name
    }

    fn rows(&self, s: usize) -> usize {
        SECTIONS[s].lines.len()
    }

    fn row(&self, s: usize, r: usize) -> Row<'_> {
        let line = &SECTIONS[s].lines[r];
        let (value, lock, kind, changed) = match line.kind {
            Kind::Fact(f) => (0, Some(super::facts::why(f)), self.facts.kind(f), false),
            Kind::Choice(slot) => {
                let lock = self.machine.lock(slot, &self.now);
                let value = self.machine.effective(&self.now)[slot];
                (value, lock.map(|l| l.why), tui::Kind::Option, self.now[slot] != self.kept[slot])
            }
        };
        let (value, help) = self.words(line, value);
        Row { name: line.label, value, help, lock, kind, changed }
    }

    fn step(&mut self, s: usize, r: usize, forward: bool) -> bool {
        let line = &SECTIONS[s].lines[r];
        let Kind::Choice(slot) = line.kind else { return false };
        if self.machine.lock(slot, &self.now).is_some() {
            return false;
        }
        let n = line.values.len() as u8;
        let mut v = self.machine.effective(&self.now)[slot];
        for _ in 1..n {
            v = if forward { (v + 1) % n } else { (v + n - 1) % n };
            if self.machine.offers(slot, v) {
                self.put(slot, v);
                return true;
            }
        }
        false
    }
}

/// "Native, 2560 x 1600", or nothing when the size is not known.
fn native((w, h): (u32, u32)) -> ([u8; 24], usize) {
    let mut out = ([0u8; 24], 0);
    if w == 0 || h == 0 || w > 99_999 || h > 99_999 {
        return out;
    }
    let mut push = |s: &[u8]| {
        out.0[out.1..out.1 + s.len()].copy_from_slice(s);
        out.1 += s.len();
    };
    push(b"Native, ");
    push(crate::display::tui::widget::dec(w as u64).as_bytes());
    push(b" \xD7 ");
    push(crate::display::tui::widget::dec(h as u64).as_bytes());
    out
}

/// The size `value` of `MODE` asks for; None for the native one.
pub fn mode_size(value: u8) -> Option<(u32, u32)> {
    MODES.get(value as usize).copied().filter(|m| m.0 != 0)
}
