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

//! The signboard's panel: the machine in numbers, the same readings the
//! world is lit by. A rate needs two readings, so the panel keeps the one
//! from a second ago and writes its lines once a second; between, it holds
//! still and costs no repaint. While it is open it also asks the anonymity
//! networks whether they are up (`nets`), every few seconds.

use alloc::string::String;
use alloc::vec::Vec;

mod busy;
pub(in crate::world) mod nets;
mod nets_ask;
mod paint;
mod text;

use super::reading::Reading;

/// How far apart the two readings a rate is taken over are.
const SPAN_MS: u64 = 1000;

#[derive(Default)]
pub struct Panel {
    pub open: bool,
    then: Option<Reading>,
    pub lines: Vec<String>,
    /// The networks' lines and the store's, and when they were asked.
    nets: Option<(u64, [String; 3])>,
}

impl Panel {
    /// Take a reading. True when the panel's lines changed.
    pub fn sample(&mut self, now: &Reading) -> bool {
        let Some(then) = self.then.as_ref() else {
            self.then = Some(now.clone());
            self.lines = text::lines(now, None);
            return true;
        };
        let span = now.totals.at_ms.saturating_sub(then.totals.at_ms);
        if span < SPAN_MS && !self.lines.is_empty() {
            return false;
        }
        let mut lines = text::lines(now, Some((then, span)));
        self.ask_nets(now.totals.at_ms, &mut lines);
        self.then = Some(now.clone());
        let changed = lines != self.lines;
        self.lines = lines;
        changed
    }
}
