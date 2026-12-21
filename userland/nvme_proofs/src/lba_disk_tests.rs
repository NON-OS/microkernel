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

//! A 4096-byte disk driven through the client's real plan reads and writes
//! exactly as a 512-byte disk would.

use crate::lba_map::{chunks, lbas_per_request, plan};
use crate::lba_map_tests::BUFFER;

/// A namespace of `lba_size`-byte LBAs that only moves whole LBAs, and the
/// client's read and write on it, built from the plan exactly as
/// client/read_blocks.rs and client/write_blocks.rs build theirs.
struct Disk {
    lba_size: usize,
    bytes: Vec<u8>,
    per: u64,
    commands: usize,
}

impl Disk {
    fn read_lbas(&mut self, lba: u64, n: u64, out: &mut [u8]) {
        assert!(n >= 1 && n <= self.per, "a command past the capsule's ceiling");
        assert_eq!(out.len(), n as usize * self.lba_size);
        let at = lba as usize * self.lba_size;
        out.copy_from_slice(&self.bytes[at..at + out.len()]);
        self.commands += 1;
    }

    fn write_lbas(&mut self, lba: u64, n: u64, data: &[u8]) {
        assert!(n >= 1 && n <= self.per, "a command past the capsule's ceiling");
        assert_eq!(data.len(), n as usize * self.lba_size);
        let at = lba as usize * self.lba_size;
        self.bytes[at..at + data.len()].copy_from_slice(data);
        self.commands += 1;
    }

    fn read(&mut self, sector: u64, out: &mut [u8]) {
        let ls = self.lba_size;
        let p = plan(sector, out.len(), ls as u32).unwrap();
        for part in [p.head, p.tail].into_iter().flatten() {
            let mut block = vec![0u8; ls];
            self.read_lbas(part.lba, 1, &mut block);
            out[part.at..part.at + part.len]
                .copy_from_slice(&block[part.offset..part.offset + part.len]);
        }
        if let Some(w) = p.body {
            for (lba, n, off) in chunks(w, self.per, ls as u32) {
                let at = w.at + off;
                self.read_lbas(lba, n, &mut out[at..at + n as usize * ls]);
            }
        }
    }

    fn write(&mut self, sector: u64, data: &[u8]) {
        let ls = self.lba_size;
        let p = plan(sector, data.len(), ls as u32).unwrap();
        for part in [p.head, p.tail].into_iter().flatten() {
            let mut block = vec![0u8; ls];
            self.read_lbas(part.lba, 1, &mut block);
            block[part.offset..part.offset + part.len]
                .copy_from_slice(&data[part.at..part.at + part.len]);
            self.write_lbas(part.lba, 1, &block);
        }
        if let Some(w) = p.body {
            for (lba, n, off) in chunks(w, self.per, ls as u32) {
                let at = w.at + off;
                self.write_lbas(lba, n, &data[at..at + n as usize * ls]);
            }
        }
    }
}

#[test]
fn a_4k_disk_through_the_client_reads_and_writes_as_a_512_byte_disk() {
    let mut s = 0x9e37_79b9_7f4a_7c15u64;
    let mut rng = move || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        s
    };
    for (lba_size, mdts) in [(4096usize, 0u8), (4096, 1), (512, 1), (512, 0), (8192, 0)] {
        let per = lbas_per_request(mdts, lba_size as u32, BUFFER);
        let size = 64 * 4096;
        let init: Vec<u8> = (0..size).map(|_| rng() as u8).collect();
        let mut disk = Disk { lba_size, bytes: init.clone(), per, commands: 0 };
        let mut model = init;
        for _ in 0..2_000 {
            let sectors = 1 + (rng() % 100) as usize;
            let sector = rng() % (size / 512 - sectors) as u64;
            let at = sector as usize * 512;
            let len = sectors * 512;
            if rng() % 2 == 0 {
                let data: Vec<u8> = (0..len).map(|_| rng() as u8).collect();
                disk.write(sector, &data);
                model[at..at + len].copy_from_slice(&data);
                assert_eq!(disk.bytes, model, "a write touched bytes it was not given");
            } else {
                let mut out = vec![0u8; len];
                disk.read(sector, &mut out);
                assert_eq!(out, model[at..at + len], "read {sector}+{sectors}");
            }
        }
        assert!(disk.commands > 0);
    }
}
