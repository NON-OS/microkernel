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

//! The hostile hardware of the aml target, and the table header it wraps AML
//! in so the fuzzer reaches the parser.

use nonos_aml::exec::{Host, RegionAccess};
use nonos_aml::object::Object;

/// The hardware behind the table: every answer the next bytes of the input,
/// on a clock that moves on every look.
pub struct Hostile<'a> {
    pub answers: &'a [u8],
    pub at: usize,
    pub clock: u64,
}

impl Hostile<'_> {
    fn next(&mut self) -> u64 {
        let mut w = [0u8; 8];
        for b in &mut w {
            *b = self.answers.get(self.at % self.answers.len().max(1)).copied().unwrap_or(0xff);
            self.at += 1;
        }
        u64::from_le_bytes(w)
    }
}

impl Host for Hostile<'_> {
    fn sleep(&mut self, ms: u64) {
        self.clock = self.clock.saturating_add(ms.saturating_mul(10_000));
    }
    fn stall(&mut self, us: u64) {
        self.clock = self.clock.saturating_add(us.saturating_mul(10));
    }
    fn timer(&mut self) -> u64 {
        self.clock = self.clock.saturating_add(10);
        self.clock
    }
    fn debug(&mut self, _: &Object) {}
    fn fatal(&mut self, _: u8, _: u32, _: u64) {}
    fn region_read(&mut self, _: &RegionAccess<'_>) -> Option<u64> {
        let v = self.next();
        (v & 0xff != 0xee).then_some(v)
    }
    fn region_write(&mut self, _: &RegionAccess<'_>, _: u64) -> bool {
        self.next() & 1 == 0
    }
    fn transaction(
        &mut self,
        _: &RegionAccess<'_>,
        _: [u8; 3],
        _: Option<&[u8]>,
        data: &mut Vec<u8>,
    ) -> bool {
        let n = (self.next() % 64) as usize;
        data.clear();
        for _ in 0..n {
            data.push(self.next() as u8);
        }
        n != 0
    }
    fn gpio(&mut self, _: &[u8], _: u32, count: u32, _: Option<u64>) -> Option<u64> {
        let v = self.next();
        Some(if count >= 64 { v } else { v & ((1u64 << count) - 1) })
    }
    fn table(&mut self, _: &[u8], _: &[u8], _: &[u8]) -> Option<Vec<u8>> {
        None
    }
    fn admit_table(&mut self, _: &[u8]) -> bool {
        self.next() & 1 == 0
    }
    fn lock_word(&mut self, _: u32, new: u32) -> Option<u32> {
        Some(new)
    }
    fn lock_released(&mut self) {}
}

/// `aml` wrapped in a table header of signature `sig` with a good checksum.
pub fn table(sig: &[u8; 4], aml: &[u8]) -> Vec<u8> {
    let mut t = Vec::with_capacity(36 + aml.len());
    t.extend_from_slice(sig);
    t.extend_from_slice(&((36 + aml.len()) as u32).to_le_bytes());
    t.extend_from_slice(&[2, 0]);
    t.extend_from_slice(b"NONOS FUZZTBL1");
    t.extend_from_slice(&[1, 0, 0, 0]);
    t.extend_from_slice(b"FUZZ");
    t.extend_from_slice(&[1, 0, 0, 0]);
    t.extend_from_slice(aml);
    let sum = t.iter().fold(0u8, |s, b| s.wrapping_add(*b));
    t[9] = 0u8.wrapping_sub(sum);
    t
}
