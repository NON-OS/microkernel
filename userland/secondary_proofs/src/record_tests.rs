// NONOS Operating System (AGPL-3.0-or-later)
//! Every field of a record decides, and says its own name; what follows the
//! task a CPU runs decides nothing.

use crate::arch::aarch64::user_cpu::record::{refusal, Record};

type Field = fn(&mut Record) -> &mut u64;

/// A field, a bit of it that counts, and what the refusal names.
const FIELDS: [(Field, u32, &str); 28] = [
    // WXN, SPAN, EnIA, ATA and EnTP2.
    (|r| &mut r.sctlr, 19, "SCTLR_EL1"),
    (|r| &mut r.sctlr, 23, "SCTLR_EL1"),
    (|r| &mut r.sctlr, 31, "SCTLR_EL1"),
    (|r| &mut r.sctlr, 43, "SCTLR_EL1"),
    (|r| &mut r.sctlr, 60, "SCTLR_EL1"),
    (|r| &mut r.tcr, 7, "TCR_EL1"),
    (|r| &mut r.mair, 0, "MAIR_EL1"),
    (|r| &mut r.ttbr1, 12, "TTBR1_EL1"),
    (|r| &mut r.vectors_wrong, 0, "VBAR_EL1"),
    (|r| &mut r.pstate, 22, "PSTATE"),
    (|r| &mut r.cpacr, 16, "CPACR_EL1"),
    (|r| &mut r.cntkctl, 9, "CNTKCTL_EL1"),
    (|r| &mut r.mdscr, 12, "MDSCR_EL1"),
    (|r| &mut r.pmuserenr, 0, "PMUSERENR_EL0"),
    (|r| &mut r.gcr, 1, "GCR_EL1"),
    (|r| &mut r.zcr, 0, "ZCR_EL1"),
    (|r| &mut r.key_wrong, 0, "the kernel pointer key"),
    (|r| &mut r.isar1, 4, "ID_AA64ISAR1_EL1"),
    (|r| &mut r.isar2, 12, "ID_AA64ISAR2_EL1"),
    (|r| &mut r.pfr1, 24, "ID_AA64PFR1_EL1"),
    (|r| &mut r.mmfr0, 5, "ID_AA64MMFR0_EL1"),
    (|r| &mut r.hwcap.0, 3, "HWCAP"),
    (|r| &mut r.hwcap.1, 23, "HWCAP2"),
    (|r| &mut r.svl, 6, "the streaming vector length"),
    (|r| &mut r.ctr, 28, "CTR_EL0"),
    (|r| &mut r.dczid, 0, "DCZID_EL0"),
    (|r| &mut r.cntfrq, 0, "CNTFRQ_EL0"),
    (|r| &mut r.open, 2, "speculation"),
];

#[test]
fn a_bit_the_boot_cpu_does_not_have_refuses_by_name() {
    let boot = Record::default();
    assert_eq!(refusal(&boot, &boot), None);
    for (field, bit, name) in FIELDS {
        let mut here = boot;
        *field(&mut here) = 1 << bit;
        assert_eq!(refusal(&boot, &here), Some((name, 1 << bit)));
    }
}

#[test]
fn a_bit_only_the_boot_cpu_has_refuses_but_for_what_must_be_zero() {
    let here = Record::default();
    for (field, bit, name) in FIELDS {
        let mut boot = here;
        *field(&mut boot) = 1 << bit;
        // A CPU open to less than the boot CPU is fit to run.
        let fine = ["VBAR_EL1", "the kernel pointer key", "speculation"].contains(&name);
        assert_eq!(refusal(&boot, &here), (!fine).then_some((name, 1 << bit)));
    }
}

#[test]
fn a_cpu_as_open_as_the_boot_cpu_runs_and_one_with_wrong_vectors_never() {
    let both = Record { open: 0b110, ..Record::default() };
    assert_eq!(refusal(&both, &both), None);
    assert_eq!(refusal(&both, &Record { open: 0b111, ..both }), Some(("speculation", 1)));
    let wrong = Record { vectors_wrong: 1, key_wrong: 1, ..Record::default() };
    assert_eq!(refusal(&wrong, &wrong), Some(("VBAR_EL1", 1)));
}

#[test]
fn what_follows_the_task_or_is_not_used_decides_nothing() {
    let boot = Record::default();
    let here = Record {
        // FPEN and SMEN.
        cpacr: 0b11 << 20 | 0b11 << 24,
        // DPB, GIC and the memory model fields.
        isar1: 0xf,
        isar2: 0xf,
        pfr1: 0xf000,
        mmfr0: 0xf00,
        ..boot
    };
    assert_eq!(refusal(&boot, &here), None);
}

#[test]
fn sve_is_for_el1_alone_whatever_the_reset_left() {
    for reset in [0, 0b01 << 16, 0b10 << 16, 0b11 << 16, u64::MAX] {
        let set = crate::arch::aarch64::cpu::el0_sve::sve_for_el1_only(reset);
        assert_eq!(set >> 16 & 0b11, 0b01);
        assert_eq!(set | 0b11 << 16, reset | 0b11 << 16);
    }
}
