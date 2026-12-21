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
//! The ink of the duration beside a command block.
//! One unit of a load's work: a chunk read from the store, or a block of
//! samples decoded for the waveform (loading).

use super::{Load, Phase, Source, Step, Vec, BARS, BLOCK, CHUNK};
use crate::peaks::Peaks;
use crate::track_limit::{refuse_size, READ_LIMIT, TOO_LARGE};

impl<S: Source> Load<S> {
    /// One chunk read or one block decoded; Some when the load is over.
    pub(super) fn unit(&mut self) -> Option<Step> {
        match &mut self.phase {
            Phase::Read(source) => {
                // Never past one byte over the limit, as a whole-file read
                // asks: a file that long is refused, not cut short.
                let room = READ_LIMIT.saturating_sub(self.bytes.len() as u32);
                let n = match source.chunk(room.min(CHUNK), &mut self.bytes) {
                    Ok(n) => n,
                    Err(why) => return Some(self.fail(why)),
                };
                if refuse_size(self.bytes.len() as u64).is_some() {
                    return Some(self.fail(TOO_LARGE));
                }
                if n > 0 {
                    return None;
                }
                let bytes = core::mem::take(&mut self.bytes);
                match (self.open)(bytes) {
                    Ok(dec) => self.phase = Phase::Decode(dec, Peaks::default()),
                    Err(why) => return Some(self.fail(why)),
                }
                None
            }
            Phase::Decode(dec, peaks) => {
                let mut buf = [0i16; BLOCK];
                let n = dec.next(&mut buf);
                if n > 0 {
                    peaks.push(&buf[..n]);
                    return None;
                }
                let Phase::Decode(mut dec, peaks) =
                    core::mem::replace(&mut self.phase, Phase::Over)
                else {
                    return Some(Step::Failed("the load is over"));
                };
                if !dec.rewind() {
                    return Some(Step::Failed("track cannot be rewound"));
                }
                Some(Step::Ready(dec, peaks.finish(BARS)))
            }
            Phase::Over => Some(Step::Failed("the load is over")),
        }
    }

    fn fail(&mut self, why: &'static str) -> Step {
        self.phase = Phase::Over;
        self.bytes = Vec::new();
        Step::Failed(why)
    }
}
