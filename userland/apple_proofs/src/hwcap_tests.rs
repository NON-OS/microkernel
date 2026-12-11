// NONOS Operating System (AGPL-3.0-or-later)
//! AT_HWCAP and AT_HWCAP2 from ID registers laid out as the M5 features
//! say (macOS hw.optional.arm flags): every instruction-set feature it
//! reports is named, at the bit of Linux, and none it lacks; FP and AdvSIMD read
//! as signed fields; SME, SME2, SME2p1 and SMFR0 sub-features appear only
//! once offered, each one-bit field read alone; and a field below its least
//! value sets nothing.

use crate::apple::hwcap::{hwcaps, IdRegs};

const fn at(v: u64, low: u32) -> u64 {
    v << low
}

/// The M5: FP16 in FP and AdvSIMD, DIT; SSBS absent (macOS says 0); SME
/// with SME2p1; LSE, RDM, SHA1/256/512, SHA3, AES with PMULL, CRC32, DP,
/// FHM, FlagM2, no SM3/SM4, no RNDR; DPB2, JSCVT, FCMA, LRCPC2, FRINTTS,
/// SB, EBF16, I8MM, no DGH; WFxT; ECV; LSE2 (USCAT).
fn m5() -> IdRegs {
    IdRegs {
        pfr0: at(1, 16) | at(1, 20) | at(1, 48),
        pfr1: at(2, 24),
        isar0: at(2, 4)
            | at(1, 8)
            | at(2, 12)
            | at(1, 16)
            | at(2, 20)
            | at(1, 28)
            | at(1, 32)
            | at(1, 44)
            | at(1, 48)
            | at(2, 52),
        isar1: at(2, 0)
            | at(1, 12)
            | at(1, 16)
            | at(2, 20)
            | at(1, 32)
            | at(1, 36)
            | at(2, 44)
            | at(1, 52),
        isar2: at(2, 0),
        mmfr0: at(1, 60),
        mmfr2: at(1, 32),
        smfr0: at(2, 56),
    }
}

fn bits(list: &[u32]) -> u64 {
    list.iter().fold(0, |w, &b| w | 1 << b)
}

#[test]
fn the_m5_reads_as_its_features_say() {
    let hwcap = bits(&[
        0, 1, 3, 4, 5, 6, 7, 8, 9, 10, 12, 13, 14, 15, 16, 17, 20, 21, 23, 24, 25, 26, 27, 29,
    ]);
    let hwcap2 = bits(&[0, 7, 8, 13, 14, 19, 31, 32]);
    assert_eq!(hwcaps(&m5(), false), (hwcap, hwcap2));
    assert_eq!(hwcaps(&m5(), true), (hwcap, hwcap2 | bits(&[23, 37, 38])), "SME, SME2, SME2p1");
}

#[test]
fn fp_and_simd_are_signed_fields() {
    let only = |pfr0| hwcaps(&IdRegs { pfr0, ..IdRegs::default() }, false).0;
    assert_eq!(only(0), bits(&[0, 1]), "level 0 is FP and ASIMD without half precision");
    assert_eq!(only(at(0xf, 16) | at(0xf, 20)), 0, "0xF is not implemented");
    assert_eq!(only(at(1, 16) | at(0xf, 20)), bits(&[0, 9]));
}

#[test]
fn sme_needs_the_core_and_the_offer() {
    let no_sme = IdRegs { smfr0: at(2, 56), ..m5() };
    let no_sme = IdRegs { pfr1: 0, ..no_sme };
    assert_eq!(hwcaps(&no_sme, true).1 & bits(&[23, 37, 38]), 0, "no SME on the core");
    let sme1 = IdRegs { smfr0: 0, ..m5() };
    assert_eq!(hwcaps(&sme1, true).1 & bits(&[23, 37, 38]), bits(&[23]), "SME without SME2");
}

#[test]
fn smfr0_sub_features_at_linux_bits_once_offered() {
    let all = at(1, 63) | at(0xf, 52) | at(1, 48) | at(5, 44) | at(1, 43) | at(1, 42);
    let all = all | at(0xf, 36) | at(1, 35) | at(1, 34) | at(1, 33) | at(1, 32);
    let r = IdRegs { smfr0: all | at(2, 56), ..m5() };
    let sub = bits(&[24, 25, 26, 27, 28, 29, 30, 39, 40, 41, 42]);
    assert_eq!(hwcaps(&r, true).1 & sub, sub, "every sub-feature named");
    assert_eq!(hwcaps(&r, false).1 & sub, 0, "none before the offer");
    let no_core = IdRegs { pfr1: 0, ..r };
    assert_eq!(hwcaps(&no_core, true).1 & sub, 0, "none without SME on the core");
}

#[test]
fn one_bit_sme_fields_are_read_alone() {
    let sub = bits(&[24, 25, 26, 27, 28, 29, 30, 39, 40, 41, 42]);
    let one = |smfr0| hwcaps(&IdRegs { smfr0, ..m5() }, true).1 & sub;
    assert_eq!(one(at(1, 32)), bits(&[29]), "F32F32 alone");
    assert_eq!(one(at(1, 35)), bits(&[27]), "F16F32 alone");
    assert_eq!(one(at(1, 63)), bits(&[30]), "FA64 alone");
    assert_eq!(one(at(0xe, 36)), 0, "I8I32 needs all four bits");
    assert_eq!(one(at(4, 44)), 0, "I16I32 needs 0b0101");
}

#[test]
fn a_field_below_its_value_sets_nothing() {
    let lse_v1 = IdRegs { isar0: at(1, 20), ..IdRegs::default() };
    assert_eq!(hwcaps(&lse_v1, false).0 & bits(&[8]), 0, "ATOMIC 1 is not LSE");
    let wfxt_1 = IdRegs { isar2: at(1, 0), ..IdRegs::default() };
    assert_eq!(hwcaps(&wfxt_1, false).1 & bits(&[31]), 0, "WFxT 1 is not implemented");
}
