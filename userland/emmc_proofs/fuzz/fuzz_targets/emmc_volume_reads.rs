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

//! The readers the emmc_volume target drives on any bytes alone: the card
//! registers, the READ and WRITE head and the host lists of the kernel.

use emmc_proofs::emmc::mmc::ext_csd::{ExtCsd, CMD6_MAX_MS, CMD6_MIN_MS, EXT_CSD_LEN};
use emmc_proofs::emmc::mmc::regs::{ocr_ready, ocr_sector_mode, r2, Cid, Csd};
use emmc_proofs::emmc::sd::csd::{csd_agrees, sd_sectors};
use emmc_proofs::emmc::sd::regs::{ccs, sd_cid};
use emmc_proofs::kernel_inventory::{is_intel_emmc, INTEL_EMMC_DEVICE_IDS};
use emmc_proofs::kernel_sd_host::is_sd_host;
use emmc_proofs::protocol::RW_HEADER_LEN;
use emmc_proofs::rw_parse::parse;

fn u128_at(data: &[u8], at: usize) -> u128 {
    let mut b = [0u8; 16];
    let src = data.get(at..).unwrap_or(&[]);
    let k = src.len().min(16);
    b[..k].copy_from_slice(&src[..k]);
    u128::from_le_bytes(b)
}

pub fn registers(data: &[u8]) {
    let reg = u128_at(data, 0);
    let _ = Cid::parse(reg);
    let _ = sd_cid(reg);
    let _ = Csd::parse(reg).sectors();
    let _ = (sd_sectors(reg), csd_agrees(reg, true), csd_agrees(reg, false));
    let words = [0, 4, 8, 12].map(|i| u128_at(data, i) as u32);
    let _ = r2(words);
    let ocr = words[0];
    let _ = (ocr_ready(ocr), ocr_sector_mode(ocr), ccs(ocr));
    let mut raw = [0u8; EXT_CSD_LEN];
    let k = data.len().min(EXT_CSD_LEN);
    raw[..k].copy_from_slice(&data[..k]);
    let e = ExtCsd::new(raw);
    for index in 0..=u8::MAX {
        let ms = e.switch_ms(index);
        assert!((CMD6_MIN_MS..=CMD6_MAX_MS).contains(&ms), "a SWITCH waits {ms} ms");
    }
    let _ = (e.boot_sectors(), e.rpmb_sectors(), e.cache_kib(), e.cache_on(), e.hs_hz());
    let _ = (e.rev(), e.device_type(), e.sec_count(), e.partition_access());
    assert!(e.bus_test_same(&e));
}

pub fn head(data: &[u8]) {
    let capacity = u128_at(data, RW_HEADER_LEN) as u64;
    let max = (u128_at(data, RW_HEADER_LEN + 8) as u32) % 1024;
    if let Ok((lba, n)) = parse(data, capacity, max) {
        assert!(n >= 1 && n <= max, "a run of {n} past the most of {max}");
        assert!(lba.checked_add(n as u64).is_some_and(|end| end <= capacity));
    }
}

pub fn lists(data: &[u8]) {
    let w = u128_at(data, 0);
    let (vendor, device) = (w as u16, (w >> 16) as u16);
    let (class, subclass, progif) = ((w >> 32) as u8, (w >> 40) as u8, (w >> 48) as u8);
    if is_intel_emmc(vendor, device, class, subclass) {
        assert!(vendor == 0x8086 && class == 0x08 && subclass == 0x05);
        assert!(INTEL_EMMC_DEVICE_IDS.contains(&device));
    }
    let _ = is_sd_host(vendor, device, class, subclass, progif);
}
