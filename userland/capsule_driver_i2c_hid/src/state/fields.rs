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

//! What the driver holds of one device: the bus, address and registers, its
//! layouts, the repeat and gesture state, and its counts.

use alloc::vec::Vec;

use nonos_libc::Deadline;

use super::{FrameRepeat, LastRead, PadQuiet};
use crate::drive::{Doorbell, Pace, Recover};
use crate::hid::{MouseLayout, Multitouch, TouchLayout};
use crate::input::{DropRun, TouchGesture};
use crate::keys::Interface;

pub struct State {
    pub i2c_port: u32,
    pub i2c_pid: u32,
    pub addr: u8,
    pub descriptor: [u8; 30],
    pub descriptor_len: usize,
    pub input_register: u16,
    pub input_len: usize,
    pub last_buttons: u8,
    pub probes: u64,
    pub input_polls: u64,
    pub input_reports: u64,
    pub post_failures: u64,
    /// The run of refused posts going on, if any (input::drop_run).
    pub drops: DropRun,
    pub woke: bool,
    /// The buffer each frame is read into, as long as the poll's read. It is
    /// cleared once the frame's report is handed on.
    pub frame: Vec<u8>,
    /// What the last read of the input register brought.
    pub last_read: LastRead,
    /// The last pointer sample and how often it has come again unchanged.
    pub repeat: FrameRepeat,
    // The absolute field map from the report descriptor, and the gesture state
    // that turns its reports into pointer events. Empty for a relative mouse.
    pub touch_layout: TouchLayout,
    /// Every finger: a touchscreen, or a pad that reports them in parallel.
    pub mt: Multitouch,
    /// The relative mouse collection, parsed from the same descriptor: what a
    /// pad reports while it stays in mouse mode (it refused input mode 3, or
    /// has no precision touchpad collection).
    pub mouse_layout: MouseLayout,
    pub gesture: TouchGesture,
    /// The keys the descriptor declares, with their held keys, lock and
    /// repeat: an I2C keyboard, or the keys of a combined device.
    pub keys: Option<Interface>,
    /// A device declared a keyboard whose keys this driver cannot read: the
    /// driver stays up to say so to whoever asks (setup's notice).
    pub undriven_keyboard: bool,
    /// The Caps Lock light as last sent to the keyboard: dark at bind.
    pub lit: bool,
    /// When the gesture's click is let go for touch reports gone silent.
    pub pad_quiet: PadQuiet,
    /// The pad's interrupt line, where the controller senses one.
    pub doorbell: Doorbell,
    /// When the loop next reads the pad, slower while it is quiet.
    pub pace: Pace,
    /// Whether touchpad mode was set, and setting it again after a reset.
    pub recover: Recover,
    /// Nothing is left to drive: the device is no touchpad or mouse. The
    /// server loop leaves.
    pub done: bool,
    /// When the first window for a pad to come up ends (setup/run.rs).
    pub probe_window: Deadline,
    /// When the search for a pad began, for the rest between asks after the
    /// window (setup/run.rs `reprobe_rest_ms`).
    pub probe_since_ms: u64,
    /// The line that the window passed with no pad was already printed.
    pub window_said: bool,
    /// The line that setup is retrying was already printed.
    pub said_retrying: bool,
}
