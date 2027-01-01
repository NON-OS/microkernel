// NONOS Operating System (AGPL-3.0-or-later)
//! Each source is found raised exactly when its own registers say so, and
//! quieting one leaves it unable to raise a FIQ with every other field kept.

use crate::apple::fiq_sources::*;

/// Values with every IMODE, every raised bit and unrelated bits set and clear,
/// so a decision that reads a field it should not is caught.
fn samples() -> impl Iterator<Item = u64> {
    let fields = [
        0,
        TIMER_ENABLE,
        TIMER_IMASK,
        TIMER_ISTATUS,
        IPI_SR_PENDING,
        PMCR0_IACT,
        UPMSR_IACT,
        0xff,
        1 << 20,
        1 << 30,
        1 << 63,
        u64::MAX,
    ];
    let imodes = (0..8u64).flat_map(|m| [m << 8, m << 16]);
    fields.into_iter().chain(imodes).flat_map(move |a| {
        (0..8u64).flat_map(move |m| [a | (m << 8), a | (m << 16), a | (m << 8) | (m << 16)])
    })
}

#[test]
fn a_timer_fires_only_enabled_met_and_unmasked() {
    for low in 0..8u64 {
        for high in [0, 0xf8, 1 << 40, !7] {
            let ctl = high | low;
            let expect = low == TIMER_ENABLE | TIMER_ISTATUS;
            assert_eq!(timer_firing(ctl), expect, "ctl {ctl:#x}");
        }
    }
}

#[test]
fn a_masked_timer_never_fires_and_keeps_its_state() {
    for ctl in samples() {
        let masked = timer_masked(ctl);
        assert!(!timer_firing(masked), "ctl {ctl:#x}");
        assert_eq!(masked & !TIMER_IMASK, ctl & !TIMER_IMASK);
    }
}

#[test]
fn nothing_set_raises_nothing() {
    assert_eq!(raised(&Snapshot::default()), Raised::default());
    assert!(!Raised::default().any());
    let all_off = Snapshot { fast_ipi: true, ..Snapshot::default() };
    assert!(!raised(&all_off).any());
}

#[test]
fn each_timer_is_read_from_its_own_register() {
    let firing = TIMER_ENABLE | TIMER_ISTATUS;
    let p = raised(&Snapshot { cntp_ctl: firing, ..Snapshot::default() });
    assert_eq!(p, Raised { phys_timer: true, ..Raised::default() });
    let v = raised(&Snapshot { cntv_ctl: firing, ..Snapshot::default() });
    assert_eq!(v, Raised { virt_timer: true, ..Raised::default() });
    let both = raised(&Snapshot { cntp_ctl: firing, cntv_ctl: firing, ..Snapshot::default() });
    assert!(both.phys_timer && both.virt_timer && both.any());
}

#[test]
fn a_fast_ipi_counts_only_on_a_core_that_has_them() {
    for ipi_sr in samples() {
        let pending = ipi_sr & IPI_SR_PENDING != 0;
        let with = raised(&Snapshot { fast_ipi: true, ipi_sr, ..Snapshot::default() });
        assert_eq!(with.fast_ipi, pending, "ipi_sr {ipi_sr:#x}");
        let without = raised(&Snapshot { fast_ipi: false, ipi_sr, ..Snapshot::default() });
        assert!(!without.fast_ipi, "ipi_sr {ipi_sr:#x}");
    }
}

#[test]
fn the_core_counters_raise_only_in_fiq_mode_and_active() {
    for pmcr0 in samples() {
        let expect = (pmcr0 >> 8) & 0b111 == 4 && pmcr0 & PMCR0_IACT != 0;
        let got = raised(&Snapshot { pmcr0, ..Snapshot::default() }).core_pmc;
        assert_eq!(got, expect, "pmcr0 {pmcr0:#x}");
    }
}

#[test]
fn the_uncore_counters_raise_only_in_fiq_mode_active_and_present() {
    for upmcr0 in samples() {
        for upmsr in [0, UPMSR_IACT, !UPMSR_IACT, u64::MAX] {
            let expect = (upmcr0 >> 16) & 0b111 == 4 && upmsr & UPMSR_IACT != 0;
            let s = Snapshot { fast_ipi: true, upmcr0, upmsr, ..Snapshot::default() };
            assert_eq!(raised(&s).uncore_pmc, expect, "upmcr0 {upmcr0:#x} upmsr {upmsr:#x}");
            let absent = Snapshot { fast_ipi: false, ..s };
            assert!(!raised(&absent).uncore_pmc);
        }
    }
}

#[test]
fn quieted_counters_cannot_raise_and_keep_their_other_fields() {
    for v in samples() {
        let p = pmcr0_quiet(v);
        assert!(!raised(&Snapshot { pmcr0: p, ..Snapshot::default() }).core_pmc);
        assert_eq!(p & (PMCR0_IMODE | PMCR0_IACT), 0);
        assert_eq!(p & !(PMCR0_IMODE | PMCR0_IACT), v & !(PMCR0_IMODE | PMCR0_IACT));

        let u = upmcr0_quiet(v);
        let s = Snapshot { fast_ipi: true, upmcr0: u, upmsr: u64::MAX, ..Snapshot::default() };
        assert!(!raised(&s).uncore_pmc);
        assert_eq!(u & !UPMCR0_IMODE, v & !UPMCR0_IMODE);
    }
}

#[test]
fn the_fields_sit_where_the_registers_put_them() {
    assert_eq!(PMCR0_IMODE, 0x700);
    assert_eq!(PMCR0_IMODE_FIQ, 0x400);
    assert_eq!(PMCR0_IACT, 0x800);
    assert_eq!(UPMCR0_IMODE, 0x7_0000);
    assert_eq!(UPMCR0_IMODE_FIQ, 0x4_0000);
    assert_eq!((TIMER_ENABLE, TIMER_IMASK, TIMER_ISTATUS), (1, 2, 4));
}

#[test]
fn any_one_source_alone_is_some_source() {
    let none = Raised::default();
    for one in [
        Raised { fast_ipi: true, ..none },
        Raised { phys_timer: true, ..none },
        Raised { virt_timer: true, ..none },
        Raised { core_pmc: true, ..none },
        Raised { uncore_pmc: true, ..none },
    ] {
        assert!(one.any(), "{one:?}");
    }
}
