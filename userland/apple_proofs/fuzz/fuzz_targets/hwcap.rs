// NONOS Operating System (AGPL-3.0-or-later)
//! AT_HWCAP and AT_HWCAP2 from any ID register values: never a panic; never
//! a bit outside the ones the table names; no SME bit unless offered and the
//! core has SME; and the same registers always give the same words.

#![no_main]

use apple_proofs::apple::hwcap::{hwcaps, IdRegs};
use libfuzzer_sys::fuzz_target;

const HWCAP_NAMED: u64 = 0x3fbf_f7fb;
const HWCAP2_NAMED: u64 = (1 << 0)
    | (1 << 7)
    | (1 << 8)
    | (1 << 13)
    | (1 << 14)
    | (1 << 15)
    | (1 << 16)
    | (1 << 19)
    | (1 << 31)
    | (1 << 32);
const SME: u64 = (1 << 23) | (1 << 37) | (1 << 38) | SME_SUB;
/// SMFR0 sub-features: FA64, I16I64, F64F64, I16I32, B16B16, F16F16,
/// I8I32, F16F32, B16F32, BI32I32 and F32F32.
const SME_SUB: u64 = (0x7f << 24) | (0xf << 39);

fuzz_target!(|data: &[u8]| {
    if data.len() < 65 {
        return;
    }
    let w = |i: usize| u64::from_le_bytes(data[1 + 8 * i..9 + 8 * i].try_into().unwrap());
    let r = IdRegs {
        pfr0: w(0),
        pfr1: w(1),
        isar0: w(2),
        isar1: w(3),
        isar2: w(4),
        mmfr0: w(5),
        mmfr2: w(6),
        smfr0: w(7),
    };
    let offered = data[0] & 1 == 1;
    let (h, h2) = hwcaps(&r, offered);
    assert_eq!(h & !HWCAP_NAMED, 0, "an unnamed HWCAP bit: {h:#x}");
    assert_eq!(h2 & !(HWCAP2_NAMED | SME), 0, "an unnamed HWCAP2 bit: {h2:#x}");
    if !offered || (r.pfr1 >> 24) & 0xf == 0 {
        assert_eq!(h2 & SME, 0, "SME named while not offered or absent");
    }
    assert_eq!(hwcaps(&r, offered), (h, h2));
});
