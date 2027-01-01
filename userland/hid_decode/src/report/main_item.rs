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

//! The main items (HID 1.11, 6.2.2.4 to 6.2.2.6): collections open and
//! close, Input items lay out the reports this driver reads, Output items
//! the report a keyboard's Caps Lock light is sent in, and Feature items
//! are held to the same bounds but not read.

use super::apps::hand;
use super::input::Input;
use super::leds;
use super::limits::{Refused, MAX_DEPTH};
use super::walk::Walk;

const INPUT: u8 = 0x8;
const OUTPUT: u8 = 0x9;
const COLLECTION: u8 = 0xA;
const FEATURE: u8 = 0xB;
const END_COLLECTION: u8 = 0xC;
// Input item flags: Constant, Variable (not Array), Relative.
const CONSTANT: u32 = 1 << 0;
const VARIABLE: u32 = 1 << 1;
const RELATIVE: u32 = 1 << 2;
/// Generic desktop Keyboard and Keypad, whose lights are read.
const KEYBOARD_APPS: [u32; 2] = [0x0001_0006, 0x0001_0007];

impl Walk {
    pub(super) fn main(&mut self, item: super::item::Item) -> Result<(), Refused> {
        match item.tag {
            COLLECTION if self.depth == MAX_DEPTH => Err(Refused),
            COLLECTION => {
                if self.depth == 0 {
                    self.app = self.l.usage(0);
                    self.apps = self.apps.saturating_add(1);
                    self.layout.keyboard |= KEYBOARD_APPS.contains(&self.app);
                }
                self.depth += 1;
                Ok(())
            }
            END_COLLECTION => self.depth.checked_sub(1).map(|d| self.depth = d).ok_or(Refused),
            INPUT => self.input(item.data),
            OUTPUT => self.output(item.data),
            FEATURE => self.g.now.bits().and_then(|bits| self.hold(bits)).map(drop),
            _ => Ok(()),
        }
    }

    /// Lay the item bits into its output report, and take the Caps Lock
    /// light of a keyboard from it. An output report past the bounds of the
    /// cursors is not refused, as Output items were not laid out before:
    /// its light is just not taken.
    fn output(&mut self, flags: u32) -> Result<(), Refused> {
        let g = self.g.now;
        let bits = self.hold(g.bits()?)?;
        let Ok(at) = self.out_cursors.claim(g.id, bits) else { return Ok(()) };
        if self.hold(at + bits).is_err() {
            return Ok(());
        }
        let lit = flags & CONSTANT == 0 && self.depth != 0 && KEYBOARD_APPS.contains(&self.app);
        if lit {
            let variable = flags & VARIABLE != 0;
            let l = &self.l;
            let out = Input { id: g.id, app: self.apps, at, g, variable, relative: false, l };
            leds::take(&mut self.layout.leds, &out);
        }
        // The light's report is as long as every Output item of its ID makes
        // it, padding and those after the light's own included.
        if let Some(l) = self.layout.leds.as_mut().filter(|l| l.id == g.id) {
            l.len = u16::try_from((at + bits).div_ceil(8)).unwrap_or(u16::MAX);
        }
        Ok(())
    }

    /// Lay the item bits into its report, then hand its fields to the
    /// collection kind they are in. Constant fields are padding.
    fn input(&mut self, flags: u32) -> Result<(), Refused> {
        let g = self.g.now;
        let bits = g.bits()?;
        let at = self.cursors.claim(g.id, bits)?;
        self.hold(at + bits)?;
        if flags & CONSTANT != 0 || self.depth == 0 {
            return Ok(());
        }
        let (variable, relative) = (flags & VARIABLE != 0, flags & RELATIVE != 0);
        let inp = Input { id: g.id, app: self.apps, at, g, variable, relative, l: &self.l };
        hand(self.app, &mut self.layout, &inp);
        Ok(())
    }
}
