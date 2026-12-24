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

//! What a read copied out of a stream stays there until its answer reaches
//! the reader. A reader that gave up waiting never saw the answer, which
//! the kernel dropped, and the bytes it carried were already gone: the
//! stream had a hole the far end would never fill. Now the serve loop,
//! once the kernel says whether the answer arrived, drops them or keeps
//! them for the reader's next read.

use super::table::Stream;

impl Stream {
    /// The read copied the first `take` bytes of `inbound` out.
    pub fn hand(&mut self, take: usize) {
        self.handed = take.min(self.inbound.len());
    }

    /// The answer of the last read `delivered` or not: its bytes are dropped,
    /// or left for the next read.
    pub fn settle(&mut self, delivered: bool) {
        if delivered {
            let n = self.handed.min(self.inbound.len());
            self.inbound.drain(..n);
        }
        self.handed = 0;
    }
}
