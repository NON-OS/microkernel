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

//! The checks of the `nvme_write` fuzz target: what a sector write must
//! leave on the model drive, by an independent reading.

use crate::drive::{byte_at, Drive, BUFFER};
use crate::hardware::nvme::error::DriverNvmeError as E;
use crate::hardware::write_blocks;

pub fn run(ls: u8, mdts: u8, sector: u64, nsect: usize, salt: u8, bad: &[u8]) {
    let odd = [0, 256, 768, 4097, 1 << 16, 1 << 20, u32::MAX, 1 << 31];
    let lba = if ls & 0x80 != 0 { odd[usize::from(ls & 7)] } else { 512 << (ls % 7) };
    let drive = Drive::new(lba, mdts, bad);
    crate::DRIVE.with(|d| *d.borrow_mut() = drive);
    let data: Vec<u8> = (0..nsect * 512).map(|j| (j as u8).wrapping_mul(7) ^ salt ^ 0x3C).collect();
    let got = write_blocks(sector, &data);
    let d = crate::DRIVE.with(|d| std::mem::take(&mut *d.borrow_mut()));
    let ok_size = lba.is_power_of_two() && (512..=BUFFER as u32).contains(&lba);
    let limit =
        if mdts == 0 || u32::from(mdts) + 12 >= 64 { BUFFER } else { BUFFER.min(1 << (mdts + 12)) };
    let per = if ok_size { limit / u64::from(lba) } else { 0 };
    let want = match (data.len(), ok_size, per) {
        (0, ..) => Err(E::InvalidArgument),
        (_, false, _) | (_, _, 0) => Err(E::Unsupported),
        _ => d.first_bad.map_or(Ok(()), Err),
    };
    assert_eq!(got, want, "a write of {nsect} sectors at {sector} on {lba}-byte LBAs");
    assert!(d.commands.iter().all(|&(_, _, n)| u64::from(n) <= per), "a command past MDTS");
    let (start, end) = (sector * 512, sector * 512 + data.len() as u64);
    if got.is_ok() && !data.is_empty() {
        let ls = u64::from(lba);
        let written: Vec<u64> =
            d.commands.iter().filter(|c| c.0).flat_map(|&(_, l, n)| l..l + u64::from(n)).collect();
        assert_eq!(
            written,
            (start / ls..end.div_ceil(ls)).collect::<Vec<_>>(),
            "each LBA touched, once, in order"
        );
    }
    // Every byte the drive kept is the one it held, or inside the sectors the
    // caller's; after a write taken, inside the sectors only the caller's.
    for (&l, block) in &d.kept {
        for (k, &b) in block.iter().enumerate() {
            let i = l * u64::from(lba) + k as u64;
            let caller = (start..end).contains(&i).then(|| data[(i - start) as usize]);
            let held = got.is_err() || caller.is_none();
            assert!(
                Some(b) == caller || (held && b == byte_at(i)),
                "byte {i} is neither the drive's nor the caller's"
            );
        }
    }
}
