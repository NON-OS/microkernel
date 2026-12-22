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

//! Any bytes as an SDHCI host and the card behind it: every register read
//! answers with the next bytes, and every command lands the next bytes in
//! the data region, as a hostile controller or card would. The bring-up
//! never panics and never hangs (a hang is a libFuzzer timeout), and a disk
//! it serves has sectors, a bus width the host can drive, and a transfer
//! that fits the data region. The CSD, CID, OCR and EXT_CSD readers, the
//! READ and WRITE head check and the kernel's host lists hold their bounds
//! on any bytes alone.

#![no_main]

use std::cell::Cell;

use emmc_proofs::emmc::disk::{EmmcDisk, DATA_BUF_BYTES, SECTOR_SIZE};
use emmc_proofs::emmc::env::DmaBuf;
use emmc_proofs::emmc::sdhci::Host;
use libfuzzer_sys::fuzz_target;

#[path = "emmc_volume_host.rs"]
mod host;
#[path = "emmc_volume_reads.rs"]
mod reads;
use host::{Bus, Feed, Quiet, Ticks};
use reads::{head, lists, registers};

fuzz_target!(|data: &[u8]| {
    registers(data);
    head(data);
    lists(data);
    let Some((&flags, src)) = data.split_first() else { return };
    let mut table_mem = vec![0u8; 4096].into_boxed_slice();
    let mut data_mem = vec![0u8; DATA_BUF_BYTES].into_boxed_slice();
    let table = DmaBuf { va: table_mem.as_mut_ptr() as u64, bus: 0x10_0000, len: table_mem.len() };
    let region = DmaBuf { va: data_mem.as_mut_ptr() as u64, bus: 0x20_0000, len: data_mem.len() };
    let feed = Feed { src, at: Cell::new(0), now: Cell::new(0) };
    let bus = Bus { feed: &feed, data: region };
    let host = Host::new(bus, Ticks(&feed), Quiet, table, flags & 1 != 0);
    let Ok(host) = EmmcDisk::reset(host) else { return };
    let Ok(mut disk) = EmmcDisk::bring_up(host, region) else { return };
    assert!(disk.capacity_sectors() > 0, "a disk of no sectors is served");
    assert!(matches!(disk.card.width, 1 | 4 | 8), "a bus {} bits wide", disk.card.width);
    assert!(disk.max_sectors() as usize * SECTOR_SIZE <= disk.data.len);
    let mut buf = vec![0u8; SECTOR_SIZE];
    let _ = disk.read(0, 1, &mut buf);
    let _ = disk.write(0, 1, &buf);
    let _ = disk.flush();
    disk.quiesce();
    drop((table_mem, data_mem));
});
