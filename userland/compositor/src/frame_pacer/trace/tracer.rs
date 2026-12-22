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

//! The frame tracer the compositor carries. Off, every hook is one test of
//! a flag; on, each frame that drew anything is one line on the debug
//! channel (serial in a build with capsule serial output, and the
//! the inbox of compositor).

use super::calib::Calib;
use super::clock::{self, Source};
use super::line;
use super::record::FrameRecord;

mod end;
mod stamp;

use end::emit;

pub struct Tracer {
    on: bool,
    src: Source,
    calib: Calib,
    per_ms: Option<u64>,
    frame: u32,
    rec: FrameRecord,
    /// The first input this frame answers (posted.rs).
    posted: Option<super::posted::Posted>,
}

impl Tracer {
    pub const fn off() -> Self {
        Tracer {
            on: false,
            src: Source::Millis,
            calib: Calib { ticks0: 0, ms0: 0 },
            per_ms: None,
            frame: 0,
            rec: FrameRecord {
                waited_ms: None,
                wake: 0,
                start: 0,
                composite: 0,
                flip: 0,
                end: 0,
                rects: 0,
                pixels: 0,
                direct: 0,
            },
            posted: None,
        }
    }

    pub fn is_on(&self) -> bool {
        self.on
    }

    pub fn set(&mut self, on: bool) {
        *self = Tracer::off();
        if on {
            self.on = true;
            self.src = clock::source();
            self.calib = Calib { ticks0: clock::now(self.src), ms0: clock::millis() };
            // The clock page rate, or none, measured against the uptime clock.
            self.per_ms = clock::page_per_ms(self.src);
            if let Some(r) = self.per_ms {
                emit(&line::header(self.src.name(), r));
            }
        }
    }

    /// A stamp, or 0 when off: what `composed` and `flipped` are handed.
    pub fn mark(&self) -> u64 {
        if self.on {
            clock::now(self.src)
        } else {
            0
        }
    }
}
