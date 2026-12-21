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

//! Any bytes as the IDENTIFY DEVICE block of a drive. The words the driver
//! decides on (83, 86, 87, 100 to 103, 106, 117 and 118) come first in the
//! input, so each is reached at once; the rest fill the block from word 0.
//! The capacity the driver serves is exactly what a model of its rule
//! gives: the 48-bit Address feature set supported and enabled under its
//! validity bits, a 512-byte logical sector, and words 100 to 103 counting
//! at least one sector and fewer than 2^48. The model number and serial
//! shown are printable ASCII, no longer than their fields.

#![no_main]

use ahci_link_proofs::constants::ata::LBA48_LIMIT;
use ahci_link_proofs::constants::identify::{IDENTIFY_WORDS, MODEL_BYTES, SERIAL_BYTES};
use ahci_link_proofs::identity::{capacity, names, Refusal};
use libfuzzer_sys::fuzz_target;

/// The words the rule reads, in the order the input fills them.
const DECIDED: [usize; 10] = [83, 86, 87, 100, 101, 102, 103, 106, 117, 118];

fn block(data: &[u8]) -> [u16; IDENTIFY_WORDS] {
    let mut w = [0u16; IDENTIFY_WORDS];
    let mut words = data.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]]));
    for (&i, v) in DECIDED.iter().zip(&mut words) {
        w[i] = v;
    }
    for (slot, v) in w.iter_mut().zip(words) {
        *slot = v;
    }
    w
}

/// The rule, from the words of the driver in capacity.rs, address48.rs and
/// sector.rs, written apart from them.
fn model(w: &[u16; IDENTIFY_WORDS]) -> Result<u64, Refusal> {
    let valid = |v: u16| v >> 14 == 0b01;
    let lba48 = valid(w[83]) && w[83] & 1 << 10 != 0 && valid(w[87]) && w[86] & 1 << 10 != 0;
    if !lba48 {
        return Err(Refusal::No48BitAddress);
    }
    let long = valid(w[106]) && w[106] & 1 << 12 != 0;
    let sector = if long { 2 * (u64::from(w[117]) | u64::from(w[118]) << 16) } else { 512 };
    if sector != 512 {
        return Err(Refusal::SectorSize);
    }
    let n = (0..4).fold(0u64, |n, k| n | u64::from(w[100 + k]) << (16 * k));
    match n {
        0 => Err(Refusal::NoCapacity),
        n if n >= LBA48_LIMIT => Err(Refusal::PastLba48),
        n => Ok(n),
    }
}

fuzz_target!(|data: &[u8]| {
    let w = block(data);
    assert_eq!(capacity(&w), model(&w));
    let n = names(&w);
    assert!(n.model().len() <= MODEL_BYTES && n.serial().len() <= SERIAL_BYTES);
    assert!(n.model().iter().chain(n.serial()).all(|b| (0x20..0x7f).contains(b)));
});
