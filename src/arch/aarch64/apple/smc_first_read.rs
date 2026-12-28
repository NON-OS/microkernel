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

//! What the SMC said first, in lines for the boot log: where its shared
//! buffer lies, the keys that gave no value, and the temperatures. None of it
//! is known for the M5, so a boot on one is what tells it. Pure.

use super::smc_heat::{tenths_c, SENSORS};
use super::smc_keys::Key;
use super::smc_rounds::KEYS;
use super::smc_value::Value;

/// Room for every key with a space, or every temperature, and the words.
pub const LINE_MAX: usize = 128;

pub struct Line {
    bytes: [u8; LINE_MAX],
    len: usize,
}

impl Line {
    fn new(words: &[u8]) -> Self {
        let mut line = Line { bytes: [0; LINE_MAX], len: 0 };
        line.put(words);
        line
    }

    /// All of `words`, or as many as there is room for.
    fn put(&mut self, words: &[u8]) {
        for (to, from) in self.bytes.iter_mut().skip(self.len).zip(words) {
            *to = *from;
            self.len += 1;
        }
    }

    pub fn text(&self) -> &str {
        self.bytes.get(..self.len).and_then(|b| core::str::from_utf8(b).ok()).unwrap_or("?")
    }
}

/// The address of the shared buffer, as the SMC gave it.
pub fn buffer(at: u64) -> Line {
    let mut line = Line::new(b"shared buffer at 0x");
    for i in (0..16).rev() {
        line.put(&[b"0123456789ABCDEF"[(at >> (4 * i) & 0xf) as usize]]);
    }
    line
}

/// The keys that gave no value, None when each gave one.
pub fn silent(got: impl Fn(Key) -> Option<Value>) -> Option<Line> {
    let mut line = Line::new(b"no value from");
    for key in KEYS.into_iter().filter(|&k| got(k).is_none()) {
        line.put(b" ");
        line.put(&key.code().to_be_bytes());
    }
    (line.len > b"no value from".len()).then_some(line)
}

/// Each temperature believed, None when there is none.
pub fn heat(got: impl Fn(Key) -> Option<Value>) -> Option<Line> {
    let mut line = Line::new(b"temperatures in C:");
    for key in SENSORS {
        let Some(t) = tenths_c(key, got(key)) else { continue };
        line.put(b" ");
        line.put(&key.code().to_be_bytes());
        let digit = |of: u32| b'0' + (t / of % 10) as u8;
        line.put(b" ");
        match t {
            1000.. => line.put(&[digit(1000), digit(100)]),
            100.. => line.put(&[digit(100)]),
            _ => {}
        }
        line.put(&[digit(10), b'.', digit(1)]);
    }
    (line.len > b"temperatures in C:".len()).then_some(line)
}
