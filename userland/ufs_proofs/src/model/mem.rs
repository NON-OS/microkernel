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

//! Memory the modelled host reaches by bus address. In the model a bus
//! address is the host address, so the device reads and writes the regions
//! the driver hands it directly.

use std::sync::Mutex;

use crate::ufs::env::DmaBuf;

/// A region, 8-byte aligned, kept alive while the model can reach it. The
/// words are held as a raw allocation, not a Vec: the driver and the model
/// write them through their address, so no Rust reference to them lives.
pub struct Region {
    words: *mut [u64],
}

/// Every live region host span, so a bus address the driver wrote is
/// checked before the model follows it.
static LIVE: Mutex<Vec<(u64, usize)>> = Mutex::new(Vec::new());

impl Region {
    pub fn new(bytes: usize) -> Self {
        let words = Box::into_raw(vec![0u64; bytes.div_ceil(8)].into_boxed_slice());
        LIVE.lock().unwrap().push((words as *mut u64 as u64, words.len() * 8));
        Self { words }
    }

    pub fn buf(&self) -> DmaBuf {
        let va = self.words as *mut u64 as u64;
        DmaBuf { va, bus: va, len: self.words.len() * 8 }
    }
}

impl Drop for Region {
    fn drop(&mut self) {
        let at = self.words as *mut u64 as u64;
        LIVE.lock().unwrap().retain(|&(base, _)| base != at);
        // SAFETY: `words` came from Box::into_raw in `new` and is freed once,
        // here; its span left LIVE above, so the model follows it no more.
        drop(unsafe { Box::from_raw(self.words) });
    }
}

/// Whether `len` bytes at `bus` lie inside one live region; a driver that
/// points the device anywhere else fails the test here.
fn reached(bus: u64, len: usize) {
    let inside = |&(base, n): &(u64, usize)| {
        bus.checked_sub(base).is_some_and(|off| off.saturating_add(len as u64) <= n as u64)
    };
    assert!(LIVE.lock().unwrap().iter().any(inside), "device access outside every region");
}

pub fn read(bus: u64, out: &mut [u8]) {
    reached(bus, out.len());
    // SAFETY: `reached` found the span inside a live region, a raw
    // allocation no Rust reference points into.
    unsafe { std::ptr::copy_nonoverlapping(bus as *const u8, out.as_mut_ptr(), out.len()) };
}

pub fn write(bus: u64, src: &[u8]) {
    reached(bus, src.len());
    // SAFETY: `reached` found the span inside a live region, a raw
    // allocation no Rust reference points into.
    unsafe { std::ptr::copy_nonoverlapping(src.as_ptr(), bus as *mut u8, src.len()) };
}

pub fn be32(b: &[u8]) -> u32 {
    u32::from_be_bytes([b[0], b[1], b[2], b[3]])
}

pub fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}
