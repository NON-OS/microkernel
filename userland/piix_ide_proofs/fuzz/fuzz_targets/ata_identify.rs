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

//! Any 512 bytes as the IDENTIFY DEVICE data an ATA disk sends, through the
//! driver's own reader mounted by piix_ide_proofs: a disk it takes does DMA
//! and LBA, has a capacity that is neither zero nor past what its addressing
//! reaches, and is flushed with FLUSH CACHE EXT only when it takes LBA48.

#![no_main]

use libfuzzer_sys::fuzz_target;
use piix_ide_proofs::constants::ata::{IDENTIFY_WORDS, LBA28_LIMIT, LBA48_LIMIT};
use piix_ide_proofs::disk::{parse, Flush};

fuzz_target!(|data: &[u8]| {
    let w: [u16; IDENTIFY_WORDS] = core::array::from_fn(|i| {
        u16::from_le_bytes([*data.get(2 * i).unwrap_or(&0), *data.get(2 * i + 1).unwrap_or(&0)])
    });
    let Ok(id) = parse(&w) else { return };
    assert!(w[0] & 1 << 15 == 0 && w[49] & 1 << 8 != 0 && w[49] & 1 << 9 != 0);
    let limit = if id.lba48 { LBA48_LIMIT } else { LBA28_LIMIT };
    assert!(id.sectors > 0 && id.sectors <= limit, "a capacity its addressing reaches");
    if id.flush == Flush::CacheExt {
        assert!(id.lba48, "FLUSH CACHE EXT only for an LBA48 disk");
    }
});
