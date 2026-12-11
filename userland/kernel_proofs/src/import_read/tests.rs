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
//! Every extent of 0 to 3 sectors and a tail of 0, 1 or 511 bytes, every
//! offset and length to two sectors past it in steps that land on and off
//! sector edges, page-aligned and unaligned buffers, mappings short and
//! long, and ceilings of 0 to 2 pages: an accepted read touches only
//! sectors of the extent, writes only bytes of the mapping of the caller, covers
//! every byte asked, lends no more pages than the ceiling, and a refusal
//! is exactly the first rule the request breaks.

use super::rule::{plan, Ask, Extent, Read, Refusal, PAGE, SECTOR};

fn expected(e: Extent, a: Ask, ceiling: u64) -> Result<Read, Refusal> {
    if a.len == 0 {
        return Err(Refusal::Empty);
    }
    let end = a.offset as u128 + a.len as u128;
    if end > e.bytes as u128 {
        return Err(Refusal::PastExtent);
    }
    let tail = end == e.bytes as u128;
    if !a.offset.is_multiple_of(SECTOR)
        || (!a.len.is_multiple_of(SECTOR) && !tail)
        || !a.buf.is_multiple_of(PAGE)
    {
        return Err(Refusal::Unaligned);
    }
    let sectors = a.len.div_ceil(SECTOR);
    if sectors * SECTOR > a.buf_len {
        return Err(Refusal::BufferShort);
    }
    let pages = (sectors * SECTOR).div_ceil(PAGE);
    if pages > ceiling {
        return Err(Refusal::TooLong);
    }
    Ok(Read { lba: e.lba + a.offset / SECTOR, sectors, pages })
}

#[test]
fn every_small_request() {
    let lengths: Vec<u64> = (0..=6).flat_map(|k| [k * 256, k * 512 + 1, k * 512 + 511]).collect();
    let mut accepted = 0;
    for full in 0..=3u64 {
        for rest in [0, 1, 511] {
            let e = Extent { lba: 100, bytes: full * SECTOR + rest };
            if e.bytes == 0 {
                continue;
            }
            for &offset in &lengths {
                for &len in &lengths {
                    for buf in [0x10_0000u64, 0x10_0200] {
                        for buf_len in [0, 512, 1024, 4096, 8192] {
                            for ceiling in 0..=2 {
                                let a = Ask { offset, len, buf, buf_len };
                                let got = plan(e, a, ceiling);
                                assert_eq!(got, expected(e, a, ceiling), "{e:?} {a:?} {ceiling}");
                                if let Ok(r) = got {
                                    accepted += 1;
                                    let span = e.bytes.div_ceil(SECTOR);
                                    assert!(r.lba >= e.lba && r.lba + r.sectors <= e.lba + span);
                                    assert!(
                                        r.sectors * SECTOR >= len && r.sectors * SECTOR <= buf_len
                                    );
                                    assert!(
                                        r.pages <= ceiling && r.pages * PAGE >= r.sectors * SECTOR
                                    );
                                    assert_eq!((r.lba - e.lba) * SECTOR, offset);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(accepted > 100, "{accepted}");
}

#[test]
fn nothing_wraps() {
    let e = Extent { lba: u64::MAX - 1, bytes: u64::MAX };
    let a = Ask { offset: 1024, len: 512, buf: 0, buf_len: 4096 };
    assert_eq!(plan(e, a, 1), Err(Refusal::Overflow));
    let a = Ask { offset: u64::MAX - 511, len: 1024, buf: 0, buf_len: 4096 };
    assert_eq!(plan(e, a, 1), Err(Refusal::Overflow));
    // A buffer whose last byte is the address space last: one page fits,
    // a byte more would wrap.
    let a = Ask { offset: 0, len: 4096, buf: u64::MAX - PAGE + 1, buf_len: 8192 };
    assert_eq!(plan(Extent { lba: 0, bytes: 4096 }, a, 1), Err(Refusal::BufferShort));
    let a = Ask { offset: 0, len: 2048, buf: u64::MAX - PAGE + 1, buf_len: 8192 };
    assert!(plan(Extent { lba: 0, bytes: 4096 }, a, 1).is_ok());
}
