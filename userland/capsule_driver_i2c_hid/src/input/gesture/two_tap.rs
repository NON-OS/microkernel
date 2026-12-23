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

//! Two-finger tap: two fingers that touch and lift within the tap bound,
//! having scrolled no notch, are a secondary click, the right button of a
//! two-button pad. A third finger, the click button or a scroll cancels it,
//! and so does a first finger that was no tap itself when the second came.

use super::tuning::{TAP_MAX_FRAMES, TAP_TRAVEL_DIV, TWO_TAP_MAX_REPORTS};
use super::types::{TouchActions, TouchGesture};

impl TouchGesture {
    /// The first report with several fingers down. A first finger already
    /// down counts its reports and its travel against the tap, and a held
    /// clickpad press rules the tap out.
    pub(super) fn two_begin(&mut self, x_max: u32) {
        let first_tap = self.tap_ok
            && self.tip_frames <= TAP_MAX_FRAMES
            && self.tap_travel < i64::from(x_max) / TAP_TRAVEL_DIV;
        self.two_ok = !self.was_button && (!self.was_tip || first_tap);
        self.two_reports = if self.was_tip { self.tip_frames } else { 0 };
    }

    /// One report while several fingers are, or were, down.
    pub(super) fn two_report(&mut self, contacts: u32, button: bool, scrolled: bool) {
        self.two_reports = self.two_reports.saturating_add(1);
        let pressed = button || self.was_button;
        if contacts > 2 || pressed || scrolled || self.two_reports > TWO_TAP_MAX_REPORTS {
            self.two_ok = false;
        }
    }

    /// Every finger lifted after several were down.
    pub(super) fn two_lift(&mut self, act: &mut TouchActions) {
        act.secondary = self.two_ok;
        self.two_ok = false;
    }
}
