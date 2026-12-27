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

//! What the driver holds of one SPI-HID device: its descriptor and input
//! register, the layouts its report descriptor gave, the repeat and gesture
//! state, and the counts the health reply reports.

use super::FrameRepeat;
use crate::hid::{MouseLayout, Multitouch, TouchLayout};
use crate::input::{DropRun, TouchGesture};

pub struct State {
    pub descriptor: [u8; 30],
    pub descriptor_len: usize,
    pub input_register: u16,
    pub input_len: usize,
    pub last_buttons: u8,
    pub input_polls: u64,
    pub input_reports: u64,
    pub post_failures: u64,
    /// The run of refused posts going on, if any (input::drop_run).
    pub drops: DropRun,
    /// The touch field map has decoded at least one real report. Until then
    /// the relative fallback stays available: a device that never streams
    /// its absolute collection must not go silent. Once proven, unmatched
    /// frames are dropped instead of being misread as boot-mouse packets.
    pub touch_decoded: bool,
    /// Polls since the last successful touch decode. When the absolute
    /// stream goes quiet for long enough (mode changed back, device reset),
    /// the relative fallback reopens rather than staying muted forever.
    pub polls_since_touch: u32,
    /// Whether the GPIO doorbell is trusted (trust.rs): once it fired, the
    /// driver reads the input only on a fired doorbell, exact interrupt
    /// pacing with no stale re-reads, until it has been quiet TRUST_MS.
    /// Until then, and after, timed polling goes on, so a doorbell that
    /// never latches or stops tracking the pad cannot silence input.
    pub line: crate::trust::Trust,
    /// The last raw frame and how often it has repeated verbatim.
    pub repeat: FrameRepeat,
    // The absolute field map, and the gesture state below; empty for a mouse.
    pub touch_layout: TouchLayout,
    pub mt: Multitouch, // every finger: a screen, or a pad in parallel mode
    /// The relative mouse collection, parsed from the same descriptor: what a
    /// pad reports while it stays in mouse mode (it refused input mode 3, or
    /// has no precision touchpad collection).
    pub mouse_layout: MouseLayout,
    pub gesture: TouchGesture,
    /// A plain-language console line about this pad was already printed.
    pub said: bool,
}
