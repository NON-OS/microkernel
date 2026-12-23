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

//! Any cells as the interrupt specifier of an Apple AIC. What is taken is 12 or
//! 16 bytes long, of kind 0, rises or stays high, and its fields fit an event;
//! written out again it is the same specifier.

#![no_main]

use fdt_proofs::arch::fdt::irq::aic_irq;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Ok(Some(irq)) = aic_irq(data) else { return };
    assert!(irq.die <= 0xff && irq.number <= 0xffff);
    let flags = if irq.edge { 1u32 } else { 4 };
    let written: Vec<u32> = match data.len() {
        12 => vec![0, irq.number, flags],
        16 => vec![0, irq.die, irq.number, flags],
        n => panic!("{n} bytes were taken"),
    };
    let bytes: Vec<u8> = written.iter().flat_map(|c| c.to_be_bytes()).collect();
    assert_eq!(bytes, data);
    assert!(data.len() == 16 || irq.die == 0);
});
