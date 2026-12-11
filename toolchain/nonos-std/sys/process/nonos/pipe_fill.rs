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

//! An output pipe filled from the kernel one message at a time, and taken from.

use super::calls::trap;
use super::limits::OUT_CHUNK;
use super::pipe::{ChildPipe, Fill, PipeKind};
use super::process::alive;

impl ChildPipe {
    /// One look, without waiting: bytes buffered, the end of the stream, or
    /// nothing yet. Only an output pipe is ever asked.
    pub(super) fn fill(&mut self) -> Fill {
        let PipeKind::Output { pid, call, buf, at, done } = &mut self.kind else {
            return Fill::Done;
        };
        if *at < buf.len() {
            return Fill::Ready;
        }
        if *done {
            return Fill::Done;
        }
        buf.resize(OUT_CHUNK, 0);
        let n = trap(*call, *pid as u64, buf.as_mut_ptr() as u64, buf.len() as u64);
        *at = 0;
        if n > 0 {
            buf.truncate(n as usize);
            return Fill::Ready;
        }
        buf.clear();
        if n < 0 {
            *done = true;
            return Fill::Done;
        }
        // Nothing queued: the stream ends once the child is gone and a last
        // read after that finds nothing left.
        if alive(*pid) {
            return Fill::Pending;
        }
        buf.resize(OUT_CHUNK, 0);
        let n = trap(*call, *pid as u64, buf.as_mut_ptr() as u64, buf.len() as u64);
        if n > 0 {
            buf.truncate(n as usize);
            return Fill::Ready;
        }
        buf.clear();
        *done = true;
        Fill::Done
    }

    /// Take what `fill` buffered, as much as `out` holds.
    pub(super) fn take(&mut self, out: &mut [u8]) -> usize {
        let PipeKind::Output { buf, at, .. } = &mut self.kind else {
            return 0;
        };
        let n = out.len().min(buf.len() - *at);
        out[..n].copy_from_slice(&buf[*at..*at + n]);
        *at += n;
        n
    }

    /// Everything `fill` buffered, onto the end of `out`.
    pub(super) fn take_all(&mut self, out: &mut Vec<u8>) {
        if let PipeKind::Output { buf, at, .. } = &mut self.kind {
            out.extend_from_slice(&buf[*at..]);
            *at = buf.len();
        }
    }
}
