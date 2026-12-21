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

//! Keyboard focus over the controls: which one the keyboard is on, moving
//! it forward and back through the live controls in the order the app laid
//! them out, and acting on it. The toolkit sees no key codes, so the app
//! maps its own keys (Tab, Shift+Tab, Enter, Space) to these calls.

use super::build::Controls;
use super::step::Step;

impl<A: Copy + PartialEq> Controls<A> {
    /// The control the keyboard is on, while it is still laid out and live.
    pub fn focused(&self) -> Option<A> {
        let f = self.focus?;
        self.targets.iter().any(|t| t.live && t.action == f).then_some(f)
    }

    /// Moves focus to the next live control, wrapping after the last; with
    /// none focused, to the first.
    pub fn focus_next(&mut self) -> Step<A> {
        self.focus_by(true)
    }

    /// Moves focus to the previous live control, wrapping before the first;
    /// with none focused, to the last.
    pub fn focus_prev(&mut self) -> Step<A> {
        self.focus_by(false)
    }

    /// Acts on the focused control, as a click on it would.
    pub fn activate(&self) -> Step<A> {
        self.focused().map_or(Step::Idle, Step::Act)
    }

    /// Drops the focus, so no control draws its ring.
    pub fn blur(&mut self) -> Step<A> {
        let had = self.focused().is_some();
        self.focus = None;
        if had {
            Step::Repaint
        } else {
            Step::Idle
        }
    }

    fn focus_by(&mut self, forward: bool) -> Step<A> {
        let live: alloc::vec::Vec<A> =
            self.targets.iter().filter(|t| t.live).map(|t| t.action).collect();
        let Some(last) = live.len().checked_sub(1) else { return Step::Idle };
        let here = self.focused().and_then(|f| live.iter().position(|&a| a == f));
        let next = match (here, forward) {
            (None, true) => 0,
            (None, false) => last,
            (Some(i), true) => {
                if i == last {
                    0
                } else {
                    i + 1
                }
            }
            (Some(i), false) => {
                if i == 0 {
                    last
                } else {
                    i - 1
                }
            }
        };
        let was = self.focused();
        self.focus = Some(live[next]);
        if was == self.focus {
            Step::Idle
        } else {
            Step::Repaint
        }
    }
}
