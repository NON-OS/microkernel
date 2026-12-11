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
//! The buffers a streamed model is read into: a free buffer large enough is
//! taken before a small one is grown, so no second layer-sized buffer is
//! made while one sits idle; and a span the heap cannot hold is a read that
//! fails with IoError::Memory, for the reader in place and the reader on a
//! thread alike, never an abort.

use std::sync::atomic::AtomicU32;
use std::sync::{Condvar, Mutex};
use tide_engine::pool::Park;
use tide_engine::tide::{ahead, IoError, PartRead, Parts, Prefetch};

/// One part of `len` bytes, each byte the low bits of its offset.
struct Bytes(u64);

impl PartRead for Bytes {
    fn read(&mut self, _: usize, offset: u64, out: &mut [u8]) -> Result<usize, IoError> {
        let n = (out.len() as u64).min(self.0.saturating_sub(offset)) as usize;
        out[..n].iter_mut().enumerate().for_each(|(i, b)| *b = (offset as usize + i) as u8);
        Ok(n)
    }
}

const BIG: u64 = 1 << 20;

#[test]
fn an_idle_large_buffer_is_taken_before_a_small_one_is_grown() {
    let mut p = Parts::new(Bytes(4 * BIG), &[4 * BIG]);
    p.start(0, 16);
    p.start(0, BIG);
    let (small, big) = (p.take().unwrap(), p.take().unwrap());
    let big_at = big.bytes.as_ptr();
    // The small buffer last on the free list: popping it would grow it.
    p.give(big);
    p.give(small);
    p.start(BIG, 2 * BIG);
    let again = p.take().unwrap();
    assert_eq!(again.bytes.as_ptr(), big_at, "the idle large buffer, not a new one");
    assert_eq!(again.data()[..4], [0, 1, 2, 3], "read at BIG, whose low bits are 0");
}

#[test]
fn a_span_past_the_heap_is_a_memory_refusal_in_place() {
    let mut p = Parts::new(Bytes(4 * BIG), &[4 * BIG]);
    p.start(0, 1 << 62);
    assert_eq!(p.take().err(), Some(IoError::Memory));
    p.start(0, 8);
    assert!(p.take().is_ok(), "the reader goes on");
}

#[derive(Default)]
struct Sleep(Mutex<()>, Condvar);

impl Park for Sleep {
    fn wait(&self, word: &AtomicU32, expected: u32) {
        let mut held = self.0.lock().unwrap();
        while word.load(std::sync::atomic::Ordering::Acquire) == expected {
            held = self.1.wait(held).unwrap();
        }
    }
    fn wake_all(&self, _: &AtomicU32) {
        let _held = self.0.lock().unwrap();
        self.1.notify_all();
    }
}

#[test]
fn a_span_past_the_heap_is_a_memory_refusal_on_the_reader_thread() {
    let (mut tide, reader) = ahead(Parts::new(Bytes(4 * BIG), &[4 * BIG]), Sleep::default());
    let thread = std::thread::spawn(move || reader.serve());
    tide.start(0, 1 << 62);
    tide.start(0, 8);
    assert_eq!(tide.take().err(), Some(IoError::Memory));
    assert_eq!(tide.take().unwrap().data(), &[0, 1, 2, 3, 4, 5, 6, 7]);
    drop(tide);
    thread.join().unwrap();
}
