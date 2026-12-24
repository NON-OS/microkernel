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

//! Any 128 bits as the CSD and the CID a card answers, as a bad or hostile
//! card might, through the readers the driver sizes and names it with
//! (`emmc/sd/csd.rs`, `emmc/mmc/regs/csd.rs`, `emmc/sd/regs.rs`,
//! `emmc/mmc/regs/cid.rs`, `emmc/info/names.rs`), held to a model read
//! from the bits: an SD CSD of version 1.0 sizes the card only with a block
//! length of 512 to 2048 bytes, and then no larger than byte addresses of
//! 32 bits reach; version 2.0 no larger than sector addresses of 32 bits
//! reach; any other version is no size. The structure agrees with the
//! capacity class only as version 1.0 with byte mode or 2.0 with sector
//! mode. An eMMC CSD defers to EXT_CSD when C_SIZE is all ones. Whatever
//! the CID holds, the name is printable ASCII inside its field, ends in no
//! space, keeps the product name with every unprintable byte a `?`, gives
//! the serial as eight hex digits of PSN, and is one IDENTIFY sends.

#![no_main]

use emmc_proofs::emmc::info::{names, sd_names, Names, MODEL_MAX};
use emmc_proofs::emmc::mmc::regs::{Cid, Csd, C_SIZE_EXT};
use emmc_proofs::emmc::sd::csd::{csd_agrees, sd_sectors};
use emmc_proofs::emmc::sd::regs::sd_cid;
use emmc_proofs::protocol::{encode_identify, MEDIUM_EMMC, MEDIUM_SD};
use libfuzzer_sys::fuzz_target;

/// The bytes a 32-bit byte address reaches, and the sectors a 32-bit
/// sector address does.
const BYTE_REACH: u64 = 1 << 32;
const SECTOR_REACH: u64 = 1 << 32;

fn field(reg: u128, hi: u32, lo: u32) -> u64 {
    ((reg >> lo) & ((1u128 << (hi - lo + 1)) - 1)) as u64
}

/// Version 1.0: (C_SIZE + 1) x 2^(C_SIZE_MULT + 2) blocks of 2^READ_BL_LEN.
fn v1_sectors(reg: u128, bl_ok: impl Fn(u64) -> bool) -> Option<u64> {
    let bl = field(reg, 83, 80);
    if !bl_ok(bl) {
        return None;
    }
    let bytes = (field(reg, 73, 62) + 1) << (field(reg, 49, 47) + 2) << bl;
    assert!(bytes <= BYTE_REACH, "a byte-addressed card of {bytes} bytes");
    Some(bytes / 512)
}

fn sd_csd(reg: u128) {
    let structure = field(reg, 127, 126);
    let want = match structure {
        0 => v1_sectors(reg, |bl| (9..=11).contains(&bl)),
        1 => Some((field(reg, 69, 48) + 1) * 1024),
        _ => None,
    };
    assert_eq!(sd_sectors(reg), want, "structure {structure}");
    if let (1, Some(s)) = (structure, want) {
        assert!(s <= SECTOR_REACH, "{s} sectors");
    }
    for sector_mode in [false, true] {
        let agrees = (structure == 0 && !sector_mode) || (structure == 1 && sector_mode);
        assert_eq!(csd_agrees(reg, sector_mode), agrees, "structure {structure}");
    }
}

fn mmc_csd(reg: u128) {
    let csd = Csd::parse(reg);
    let want = if field(reg, 73, 62) as u32 == C_SIZE_EXT {
        None
    } else {
        v1_sectors(reg, |bl| (9..=11).contains(&bl))
    };
    assert_eq!(csd.sectors(), want);
}

/// The product name as the model ends in it.
fn product(pnm: &[u8]) -> Vec<u8> {
    let end = pnm.iter().rposition(|&c| c != b' ' && c != 0).map_or(0, |i| i + 1);
    pnm[..end].iter().map(|&c| if (0x20..0x7f).contains(&c) { c } else { b'?' }).collect()
}

fn named(n: &Names, pnm: &[u8], psn: u32, medium: u8) {
    let model = n.model();
    assert!(model.len() <= MODEL_MAX);
    assert!(model.iter().all(|c| (0x20..=0x7e).contains(c)), "{model:02x?}");
    assert_ne!(model.last(), Some(&b' '), "{model:02x?}");
    let p = product(pnm);
    if !p.is_empty() {
        assert!(model.ends_with(&p) && model[..model.len() - p.len()].ends_with(b" "));
    }
    assert_eq!(n.serial, *format!("{psn:08X}").as_bytes());
    let body = encode_identify(model, &n.serial, medium);
    assert!(body.is_some(), "IDENTIFY refuses {model:02x?}");
}

fuzz_target!(|data: &[u8]| {
    let Some(raw) = data.first_chunk::<16>() else { return };
    let reg = u128::from_le_bytes(*raw);
    sd_csd(reg);
    mmc_csd(reg);
    let emmc = Cid::parse(reg);
    named(&names(&emmc), &emmc.pnm, emmc.psn, MEDIUM_EMMC);
    let sd = sd_cid(reg);
    let n = sd_names(&sd);
    assert!(n.model().starts_with(b"SD"));
    named(&n, &sd.pnm, sd.psn, MEDIUM_SD);
});
