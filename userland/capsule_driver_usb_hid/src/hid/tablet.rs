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

//! One absolute pointer report, its position scaled onto 0 to 0x7FFF, and
//! whether it has a position at all.

use nonos_libc::{
    slice::surface::input_event_post, InputEvent, INPUT_KIND_POINTER_ABS, INPUT_KIND_WHEEL,
};

use super::drop_run::DropRun;
use super::pointer_drops;
use super::post_mouse::publish_buttons;
use super::post_wire::send;

/// What one absolute pointer report says, its position scaled onto the
/// 0 to 0x7FFF range the input router maps onto the screen. `at` is false
/// when the report has no position to go by: a pen out of range, a finger
/// lifted off a touchscreen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TabletReport {
    pub buttons: u8,
    pub x: i32,
    pub y: i32,
    pub wheel: i32,
    pub at: bool,
}

/// How long a digitizer's contact may go unheard before it is lifted. A
/// touchscreen or pen reports at 100 Hz or more for as long as it touches or
/// is in range, so a silence this long is a lift report lost.
pub const SILENT_MS: u64 = 300;

/// The state of one absolute pointer interface: the buttons its last report
/// held, the run of its reports the input queue refused, and for a
/// digitizer, whether a report came since the last tick and since when none
/// has.
#[derive(Default)]
pub struct Tablet {
    buttons: u8,
    drops: DropRun,
    digitizer: bool,
    heard: bool,
    quiet_from: u64,
}

impl Tablet {
    /// An absolute pointer that reports only on change, as a mouse does.
    pub fn new() -> Self {
        Self::default()
    }

    /// A touchscreen or pen: one that names a tip switch or in-range usage.
    pub fn digitizer() -> Self {
        Self { digitizer: true, ..Self::default() }
    }

    pub fn apply(&mut self, report: TabletReport) {
        let mut ok = true;
        if report.at {
            ok &= send_abs(report.x, report.y);
        }
        if report.wheel != 0 {
            ok &= send(INPUT_KIND_WHEEL, 0, 0, 0, report.wheel);
        }
        let told = publish_buttons(self.buttons, report.buttons);
        pointer_drops::note(&mut self.drops, ok & (told == report.buttons));
        self.buttons = told;
        self.heard = true;
    }

    /// A digitizer contact unheard for SILENT_MS is lifted: its lift report
    /// was lost, and it would otherwise stay down until the device goes.
    pub fn tick(&mut self, now_ms: u64) {
        if !self.digitizer || self.buttons == 0 {
            return;
        }
        if core::mem::take(&mut self.heard) {
            self.quiet_from = now_ms;
        } else if now_ms.saturating_sub(self.quiet_from) >= SILENT_MS {
            let _ = self.release_all();
        }
    }

    /// The pointer went away: every button it held comes up. False while
    /// the input queue has refused a release, as Mouse::release_all.
    pub fn release_all(&mut self) -> bool {
        self.apply(TabletReport { buttons: 0, x: 0, y: 0, wheel: 0, at: false });
        self.buttons == 0
    }
}

/// The position, as an absolute pointer event; only a tablet posts one.
fn send_abs(x: i32, y: i32) -> bool {
    let kind = INPUT_KIND_POINTER_ABS;
    let ev = InputEvent { kind, flags: 0, code: 0, x, y, delta_x: 0, delta_y: 0, timestamp_ns: 0 };
    input_event_post(&ev) >= 0
}
