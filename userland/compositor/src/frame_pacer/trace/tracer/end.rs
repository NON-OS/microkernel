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

//! The end of a traced frame (tracer.rs): a line for a frame that drew,
//! the rate settled first, the frame's input line when it showed one; and
//! the debug channel each line goes out on.

use super::super::line;
use super::super::record::FrameRecord;
use super::Tracer;
use crate::frame_pacer::trace::clock;

impl Tracer {
    /// The frame is over: a line when it drew, and the next frame starts
    /// clean. Frames before the rate settled are not printed.
    pub fn end(&mut self) {
        if !self.on {
            return;
        }
        // A turn that drew nothing is not a frame; its input, if any, was
        // the cursor plane alone and is not carried to the next frame.
        let posted = self.posted.take();
        if self.rec.rects == 0 && self.rec.direct == 0 {
            self.rec = FrameRecord::default();
            return;
        }
        let now = clock::now(self.src);
        self.rec.end = now;
        if self.per_ms.is_none() {
            self.per_ms = self.calib.per_ms(now, clock::millis());
            if let Some(r) = self.per_ms {
                emit(&line::header(self.src.name(), r));
            }
        }
        if let Some(per_ms) = self.per_ms {
            let stages = self.rec.stages(per_ms);
            emit(&line::row(self.frame, &stages, self.rec.rects, self.rec.pixels, per_ms));
            if self.rec.direct != 0 {
                emit(&line::direct(self.frame, self.rec.direct));
            }
            if let Some(p) = posted {
                emit(&super::super::posted::input_line(self.frame, now, (self.src, per_ms), p));
            }
            self.frame = self.frame.wrapping_add(1);
        }
        self.rec = FrameRecord::default();
    }
}

pub(super) fn emit(text: &str) {
    for l in text.split_inclusive('\n') {
        let _ = nonos_libc::slice::bytes::debug_line(l.as_ref());
    }
}
