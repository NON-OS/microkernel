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

//! Any bytes as a UFS host and the device behind it: every register read
//! answers with the next bytes, and every doorbell lands the next bytes in
//! the response UPIU and the data region, as a hostile device would. The
//! bring-up never panics and never hangs (a hang is a libFuzzer timeout),
//! and a unit it serves is a real disk: 512 or 4096-byte blocks, a size in
//! bytes that fits 64 bits, a single-level LUN named once, a serial no
//! longer than its field, and a transfer that fits the data region. The
//! REPORT LUNS, READ CAPACITY, sense and response readers hold the same
//! bounds on any bytes alone.

#![no_main]

use std::cell::Cell;

use libfuzzer_sys::fuzz_target;
use ufs_proofs::ufs::bring_up::bring_up;
use ufs_proofs::ufs::disk::rw::{read, write};
use ufs_proofs::ufs::facts::upiu::AT_SENSE;
use ufs_proofs::ufs::scsi::codes::WLUN_BIT;
use ufs_proofs::ufs::scsi::luns::{self, MAX_UNITS};
use ufs_proofs::ufs::scsi::{capacity, sense};
use ufs_proofs::ufs::slot::layout::{Lists, RSP_READ};
use ufs_proofs::ufs::upiu::response::Rsp;

#[path = "ufs_volume_host.rs"]
mod host;
use host::{Hostile, Region};

fn readers(data: &[u8]) {
    let (found, n) = luns::parse(data);
    assert!(n <= MAX_UNITS);
    assert!(found[..n].windows(2).all(|w| w[0] < w[1]), "LUNs not ascending and once each");
    assert!(found[..n].iter().all(|&l| l & WLUN_BIT == 0), "a well-known LU served");
    let mut b = [0u8; 32];
    let k = data.len().min(b.len());
    b[..k].copy_from_slice(&data[..k]);
    if let Some((blocks, _)) = capacity::parse_10(&b) {
        assert!(blocks >= 1 && blocks <= u32::MAX as u64);
    }
    let (blocks, _) = capacity::parse_16(&b);
    assert!(blocks >= 1);
    let _ = sense::parse(data);
    let mut r = [0u8; RSP_READ];
    let k = data.len().min(r.len());
    r[..k].copy_from_slice(&data[..k]);
    assert!(Rsp(&r).sense().len() <= RSP_READ - AT_SENSE);
}

fuzz_target!(|data: &[u8]| {
    readers(data);
    let Some((&flags, src)) = data.split_first() else { return };
    let mut regions =
        [4096, 4096, 4096, 64 * 1024].map(|n| Region(vec![0u8; n].into_boxed_slice()));
    let [utrl, utmrl, ucd, region] = &mut regions;
    let lists = Lists {
        utrl: utrl.buf(0x10_0000),
        utmrl: utmrl.buf(0x20_0000),
        ucd: ucd.buf(0x30_0000),
        data: region.buf(0x40_0000),
    };
    let hw = Hostile { src, at: Cell::new(0), now: Cell::new(0), lists };
    let Ok(ufs) = bring_up(&hw, lists, flags & 1 != 0) else { return };
    let units: Vec<_> = ufs.units.iter().flatten().copied().collect();
    assert!(!units.is_empty(), "a bring-up that serves no unit succeeded");
    assert!(ufs.units[units.len()..].iter().all(Option::is_none), "units not packed");
    for (i, u) in units.iter().enumerate() {
        assert!(u.block_len == 512 || u.block_len == 4096, "block of {}", u.block_len);
        assert!(u.blocks.checked_mul(u.block_len as u64).is_some(), "size overflows");
        assert!(u.lun & WLUN_BIT == 0 && !units[..i].iter().any(|o| o.lun == u.lun));
        assert!(u.serial_len <= u.serial.len());
        assert!(ufs.max_blocks(u) as usize * u.block_len as usize <= ufs.max_bytes());
    }
    let u = units[0];
    let mut buf = vec![0u8; ufs.max_bytes()];
    let _ = read(&hw, &ufs, &u, 0, 1, &mut buf);
    let _ = write(&hw, &ufs, &u, 0, 1, &buf);
});
