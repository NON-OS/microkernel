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

//! A change in the terminal's size while a session runs, sent to the host
//! as a new `WINDOW`. The terminal is asked at most every `RESIZE_POLL`;
//! nsh/1 admits `WINDOW` at any time while the session runs.

use super::session::Nsh;
use super::start::{SizeOf, Start};
use crate::Refusal;
use std::time::{Duration, Instant};

/// How often the terminal is asked whether its size changed.
const RESIZE_POLL: Duration = Duration::from_millis(250);

/// How to read the terminal's size, the size last sent, and when the
/// terminal was last asked for it.
pub(super) struct Resize {
    read: Option<SizeOf>,
    sent: Option<(u16, u16)>,
    asked: Instant,
}

impl Resize {
    pub(super) fn new(start: &Start) -> Self {
        Resize { read: start.size, sent: start.window, asked: Instant::now() }
    }

    /// Sends the terminal's size when it has changed since it was last sent.
    pub(super) fn poll(&mut self, c: &mut Nsh) -> Result<(), Refusal> {
        if self.asked.elapsed() < RESIZE_POLL {
            return Ok(());
        }
        self.asked = Instant::now();
        if let Some(now) = self.read.and_then(|read| read()).filter(|n| Some(*n) != self.sent) {
            c.window(now.0, now.1)?;
            self.sent = Some(now);
        }
        Ok(())
    }
}
