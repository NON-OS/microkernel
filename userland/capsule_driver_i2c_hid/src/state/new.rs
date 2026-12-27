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

//! A fresh state for a pad not yet found, and whether it has been.

use alloc::vec;

use nonos_libc::Deadline;

use super::{FrameRepeat, LastRead, PadQuiet, State, FRAME_MAX};
use crate::drive::{Doorbell, Pace, Recover};
use crate::hid::{MouseLayout, Multitouch, TouchLayout};
use crate::input::{DropRun, TouchGesture};

impl State {
    pub fn new(i2c_port: u32, i2c_pid: u32) -> Self {
        Self {
            i2c_port,
            i2c_pid,
            addr: 0,
            descriptor: [0; 30],
            descriptor_len: 0,
            input_register: 0,
            input_len: 0,
            last_buttons: 0,
            probes: 0,
            input_polls: 0,
            input_reports: 0,
            post_failures: 0,
            drops: DropRun::new(),
            woke: false,
            frame: vec![0; FRAME_MAX],
            last_read: LastRead::default(),
            repeat: FrameRepeat::default(),
            touch_layout: TouchLayout::default(),
            mt: Multitouch::default(),
            mouse_layout: MouseLayout::default(),
            keys: None,
            undriven_keyboard: false,
            lit: false,
            gesture: TouchGesture::default(),
            pad_quiet: PadQuiet::default(),
            doorbell: Doorbell::default(),
            pace: Pace::default(),
            recover: Recover::default(),
            done: false,
            probe_window: Deadline::at(0),
            probe_since_ms: 0,
            window_said: false,
            said_retrying: false,
        }
    }

    pub fn found(&self) -> bool {
        self.descriptor_len != 0
    }

    /// The keyboard bits of the health answer: bit 0, a keyboard driven;
    /// bit 1, a keyboard found whose keys cannot be read.
    pub fn keyboard_bits(&self) -> u8 {
        let driven = self.found() && self.keys.is_some();
        u8::from(driven) | u8::from(self.undriven_keyboard) << 1
    }

    /// Nothing to drive and nothing to tell: the driver may leave.
    pub fn may_leave(&self) -> bool {
        self.done && !self.undriven_keyboard
    }
}
