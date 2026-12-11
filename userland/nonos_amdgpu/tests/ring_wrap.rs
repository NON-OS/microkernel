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

//! Every wrap case of rings of 4 to 32 dwords: from every read pointer,
//! with every amount already pending, a write of every length, then every
//! read pointer the CP could report. A queue of pending words is the model.

use nonos_amdgpu::ring::{Ring, RingError};
use std::collections::VecDeque;

/// A ring with `rptr` at `start` and `pending` words written after it.
fn placed(size: u32, start: u32, pending: u32, buf: &mut [u32]) -> (Ring, VecDeque<u32>) {
    let mut ring = Ring::new(size).expect("size");
    let mut moved = 0;
    while moved < start {
        let n = (start - moved).min(size - 1);
        ring.write(buf, &[&vec![0xDEAD; n as usize]]).expect("room");
        ring.retire((moved + n) % size).expect("retire");
        moved += n;
    }
    let words: Vec<u32> = (0..pending).map(|i| 0x1000 + i).collect();
    if pending > 0 {
        ring.write(buf, &[&words]).expect("room");
    }
    assert_eq!((ring.rptr(), ring.used()), (start, pending));
    (ring, words.into())
}

fn pending_in(ring: &Ring, buf: &[u32]) -> Vec<u32> {
    (0..ring.used()).map(|i| buf[((ring.rptr() + i) % ring.size()) as usize]).collect()
}

#[test]
fn every_write_from_every_position() {
    for size in [4u32, 8, 16, 32] {
        for start in 0..size {
            for pending in 0..size {
                for len in 1..=size {
                    let mut buf = vec![0u32; size as usize];
                    let (mut ring, mut model) = placed(size, start, pending, &mut buf);
                    let before = (ring, buf.clone());
                    let words: Vec<u32> = (0..len).map(|i| 0x2000 + i).collect();
                    let got = ring.write(&mut buf, &[&words[..len as usize / 2], &words[len as usize / 2..]]);
                    if len <= size - 1 - pending {
                        assert_eq!(got, Ok((start + pending + len) % size), "{size} {start} {pending} {len}");
                        model.extend(&words);
                    } else {
                        assert_eq!(got, Err(RingError::Full { need: len as usize, free: size - 1 - pending }));
                        assert_eq!((ring, buf.clone()), before, "a refused write changed the ring");
                    }
                    assert_eq!(pending_in(&ring, &buf), Vec::from(model.clone()));
                    assert_eq!(ring.used() + ring.free(), size - 1);
                }
            }
        }
    }
}

#[test]
fn every_read_pointer_the_cp_could_report() {
    for size in [4u32, 8, 16, 32] {
        for start in 0..size {
            for pending in 0..size {
                for rptr in 0..size + 2 {
                    let mut buf = vec![0u32; size as usize];
                    let (mut ring, model) = placed(size, start, pending, &mut buf);
                    let advance = rptr.wrapping_sub(start) % size;
                    let got = ring.retire(rptr);
                    if rptr >= size {
                        assert_eq!(got, Err(RingError::RptrOutOfRange { rptr }));
                    } else if advance > pending {
                        assert_eq!(got, Err(RingError::RptrPastWptr { rptr, wptr: (start + pending) % size }));
                        assert_eq!(ring.rptr(), start);
                    } else {
                        assert_eq!(got, Ok(advance));
                        let rest: Vec<u32> = model.iter().skip(advance as usize).copied().collect();
                        assert_eq!(pending_in(&ring, &buf), rest);
                    }
                }
            }
        }
    }
}

#[test]
fn a_bad_ring_or_buffer_is_refused() {
    for size in [0u32, 3, 5, 6, 7, 12, 100] {
        assert_eq!(Ring::new(size), Err(RingError::NotPowerOfTwo { size }));
    }
    for size in [1u32, 2] {
        assert_eq!(Ring::new(size), Err(RingError::TooSmall { size }));
    }
    let mut ring = Ring::new(8).expect("size");
    assert_eq!(ring.write(&mut [0; 7], &[&[1]]), Err(RingError::BufferSize { have: 7, want: 8 }));
    assert_eq!(ring.write(&mut [0; 8], &[]), Err(RingError::Empty));
    assert_eq!(ring.write(&mut [0; 8], &[&[], &[]]), Err(RingError::Empty));
}
