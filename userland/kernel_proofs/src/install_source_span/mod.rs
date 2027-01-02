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

//! The window one MkInstallSource call reads from a loader region: the rule
//! of the kernel, included by path, over every small region, offset and
//! length against a plain model, and at the top of the address space.

#[path = "../../../../src/syscall/microkernel/install_source_span.rs"]
pub mod install_source_span;

#[cfg(test)]
mod tests {
    use super::install_source_span::{span, Chunk, SpanRefusal, MAX_CHUNK};

    const BASE: u64 = 0x10_0000;

    #[test]
    fn a_read_inside_the_region_takes_what_is_asked() {
        let got = span(BASE, 100, 10, 20);
        assert_eq!(got, Ok(Some(Chunk { start: BASE + 10, last: BASE + 29, len: 20 })));
    }

    #[test]
    fn a_read_is_held_to_the_end_of_the_region() {
        let got = span(BASE, 100, 90, 50);
        assert_eq!(got, Ok(Some(Chunk { start: BASE + 90, last: BASE + 99, len: 10 })));
    }

    #[test]
    fn a_read_is_held_to_one_chunk() {
        let got = span(BASE, 4 * MAX_CHUNK, 0, u64::MAX).unwrap().unwrap();
        assert_eq!((got.len, got.last), (MAX_CHUNK, BASE + MAX_CHUNK - 1));
    }

    #[test]
    fn a_read_at_the_end_or_of_nothing_takes_nothing() {
        assert_eq!(span(BASE, 100, 100, 50), Ok(None));
        assert_eq!(span(BASE, 100, 0, 0), Ok(None));
        assert_eq!(span(BASE, 0, 0, 50), Ok(None));
    }

    #[test]
    fn an_offset_past_the_end_is_refused() {
        assert_eq!(span(BASE, 100, 101, 1), Err(SpanRefusal::PastEnd));
        assert_eq!(span(BASE, 100, u64::MAX, 1), Err(SpanRefusal::PastEnd));
    }

    #[test]
    fn a_chunk_past_the_top_of_memory_is_refused() {
        assert_eq!(span(u64::MAX - 4, 100, 0, 10), Err(SpanRefusal::Wraps));
        assert_eq!(span(u64::MAX, 100, 1, 1), Err(SpanRefusal::Wraps));
        let top = span(u64::MAX - 9, 10, 0, 10);
        assert_eq!(top, Ok(Some(Chunk { start: u64::MAX - 9, last: u64::MAX, len: 10 })));
    }

    /// Every chunk lies inside the region, starts at the offset and is as
    /// long as the smallest of what is left, what is asked and one chunk.
    #[test]
    fn every_chunk_lies_inside_the_region_it_reads() {
        for size in 0..24u64 {
            for offset in 0..28u64 {
                for out_len in 0..28u64 {
                    let got = span(BASE, size, offset, out_len);
                    if offset > size {
                        assert_eq!(got, Err(SpanRefusal::PastEnd));
                        continue;
                    }
                    let want = (size - offset).min(out_len);
                    match got.unwrap() {
                        None => assert_eq!(want, 0),
                        Some(c) => {
                            assert_eq!((c.start, c.len), (BASE + offset, want));
                            assert_eq!(c.last - c.start + 1, c.len);
                            assert!(c.last < BASE + size);
                        }
                    }
                }
            }
        }
    }
}
