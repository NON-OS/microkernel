// NONOS Operating System (AGPL-3.0-or-later)
//! Counts are taken only when a layout can be built from them; each die
//! tables follow one another without overlap and end where the next die
//! starts; every interrupt has exactly one mask bit and at most one line;
//! events and fast IPI requests decode and encode the documented fields.

use crate::apple::{aic_event::*, aic_layout::*, fast_ipi::*};

fn v2_counts(nr_irq: u32, last_die: u32, max_irq: u32, max_die: u32) -> Option<Counts> {
    counts_v2(nr_irq | (last_die << 24), max_irq | (max_die << 24))
}

#[test]
fn aic1_counts_come_from_info_alone() {
    let c = counts_v1(0x0000_0380).unwrap();
    assert_eq!(c, Counts { nr_irq: 0x380, max_irq: 0x400, nr_die: 1, max_die: 1 });
    // Bits above the count are those of another field, not those of the count.
    assert_eq!(counts_v1(0xabcd_0380).unwrap().nr_irq, 0x380);
    assert_eq!(counts_v1(0), None);
    assert_eq!(counts_v1(0x401), None);
}

#[test]
fn aic2_counts_come_from_info1_and_info3() {
    let c = v2_counts(0x3a0, 1, 0x400, 2).unwrap();
    assert_eq!(c, Counts { nr_irq: 0x3a0, max_irq: 0x400, nr_die: 2, max_die: 2 });
    let one = v2_counts(0x200, 0, 0x220, 1).unwrap();
    assert_eq!(one.nr_die, 1);
}

#[test]
fn counts_no_layout_can_hold_are_refused() {
    assert_eq!(v2_counts(0, 0, 0x400, 1), None, "no interrupts");
    assert_eq!(v2_counts(0x401, 0, 0x400, 1), None, "more interrupts than the tables hold");
    assert_eq!(
        v2_counts(0x10, 0, 0x40, 1),
        Some(Counts { nr_irq: 0x10, max_irq: 0x40, nr_die: 1, max_die: 1 })
    );
    assert_eq!(v2_counts(0x10, 0, 0x30, 1), None, "tables not whole words");
    assert_eq!(v2_counts(0x10, 2, 0x40, 2), None, "more dies than laid out");
    // A controller that reports no die maximum still has its one die.
    assert!(v2_counts(0x10, 0, 0x40, 0).is_some());
}

#[test]
fn every_revision_starts_where_linux_puts_it() {
    let c1 = counts_v1(0x380).unwrap();
    let l1 = layout(Revision::V1, c1);
    assert_eq!((l1.event, l1.target_cpu), (0x2004, Some(0x3000)));
    assert_eq!(l1.sw_set, 0x3000 + 4 * 0x400);
    let c = v2_counts(0x200, 0, 0x200, 1).unwrap();
    let l2 = layout(Revision::V2, c);
    assert_eq!((l2.event, l2.target_cpu, l2.sw_set), (0, None, 0x2000 + 4 * 0x200));
    let l3 = layout(Revision::V3, c);
    assert_eq!((l3.event, l3.target_cpu, l3.sw_set), (0, None, 0x10000 + 4 * 0x200));
}

/// The `aic` node of a MacBook Air M5 (J813), read by ioreg under macOS on
/// 2026-12-23: cap0-offset, maxnumirq-offset, extint-baseaddress, and one
/// value for extintrcfg-stride, intmaskset-stride and intmaskclear-stride.
#[test]
fn the_layout_is_the_one_an_m5_states() {
    assert_eq!((AIC2_INFO1, AIC2_INFO3), (0x4, 0xc));
    let at = |max_irq| layout(Revision::V3, v2_counts(1615, 0, max_irq, 1).unwrap());
    let l = at(0x1000);
    assert_eq!((l.sw_set - 4 * 0x1000, l.die_stride), (0x10000, 0x4a00));
    // Its window is 0x1cc000 long and its events come from 0x40000 in, a
    // window of their own, past the registers of the one die.
    assert_eq!((l.event, l.end), (0, 0x14a00));
    // No other table size gives that stride, so this is what it must report.
    let sizes = (1632..=0xffe0).step_by(32);
    assert_eq!(sizes.filter(|&m| at(m).die_stride == 0x4a00).collect::<Vec<_>>(), [0x1000]);
}

#[test]
fn a_dies_tables_follow_in_order_and_fill_its_stride() {
    for rev in [Revision::V1, Revision::V2, Revision::V3] {
        for max_irq in (32..=0x800).step_by(32) {
            for nr_die in 1..=4 {
                let c = Counts { nr_irq: max_irq, max_irq, nr_die, max_die: nr_die };
                let l = layout(rev, c);
                let words = 4 * (max_irq / 32);
                let start = l.sw_set - 4 * max_irq;
                assert_eq!(l.sw_clr, l.sw_set + words);
                assert_eq!(l.mask_set, l.sw_clr + words);
                assert_eq!(l.mask_clr, l.mask_set + words);
                // One word per interrupt, then five tables of a bit each.
                assert_eq!(l.die_stride, 4 * max_irq + 5 * words);
                assert_eq!(l.end, start + nr_die * l.die_stride);
            }
        }
    }
}

#[test]
fn every_interrupt_has_one_mask_bit_of_its_own() {
    let c = Counts { nr_irq: 0x3a0, max_irq: 0x400, nr_die: 2, max_die: 2 };
    let l = layout(Revision::V3, c);
    let mut seen = std::collections::HashSet::new();
    for die in 0..c.nr_die {
        for irq in 0..c.nr_irq {
            let (off, bit) = word_of(&l, die, irq);
            assert_eq!(bit.count_ones(), 1);
            assert!(off % 4 == 0);
            // Inside this die copy of the table.
            assert!(off >= die * l.die_stride && off < die * l.die_stride + 4 * (c.max_irq / 32));
            assert!(seen.insert((off, bit)), "die {die} irq {irq} shares a bit");
        }
    }
}

#[test]
fn lines_are_one_to_one_and_stay_in_the_shared_range() {
    for (nr_irq, nr_die) in [(0x380, 1), (0x3a0, 2), (1615, 1), (4096, 1), (3000, 2), (1, 1)] {
        let c = Counts { nr_irq, max_irq: 0x1000, nr_die, max_die: nr_die };
        let mut lines = std::collections::HashSet::new();
        for die in 0..nr_die + 1 {
            for irq in 0..nr_irq + 1 {
                match line_of(&c, die, irq) {
                    Some(line) => {
                        assert!(die < nr_die && irq < nr_irq);
                        assert!((FIRST_SHARED_LINE..LINE_END).contains(&line));
                        assert!(!(1020..=1023).contains(&line), "an answer of a GIC");
                        assert!(lines.insert(line));
                        assert_eq!(source_of(&c, line), Some((die, irq)));
                    }
                    None => assert!(die >= nr_die || irq >= nr_irq || die * nr_irq + irq >= 4096),
                }
            }
        }
        for line in 0..FIRST_SHARED_LINE {
            assert_eq!(source_of(&c, line), None, "IPI and per-CPU lines are not the AIC's");
        }
        for line in (1020..1024).chain([LINE_END, u32::MAX]) {
            assert_eq!(source_of(&c, line), None, "line {line}");
        }
    }
    let none = Counts { nr_irq: 0, max_irq: 0x400, nr_die: 1, max_die: 1 };
    assert_eq!(source_of(&none, 40), None);
}

#[test]
fn the_devices_of_an_m5_have_lines() {
    let c = Counts { nr_irq: 1615, max_irq: 0x1000, nr_die: 1, max_die: 1 };
    // Interrupts docs/hardware/apple-m5-j813-adt.tsv names: smc, the last of the
    // low lines, the first past it, ans, dockchannel-mtp and the highest one.
    let named = [(633, 665), (987, 1019), (988, 1024), (1143, 1179), (1277, 1313), (1614, 1650)];
    for (irq, line) in named {
        assert_eq!(line_of(&c, 0, irq), Some(line), "interrupt {irq}");
    }
}

#[test]
fn events_decode_the_documented_fields() {
    assert_eq!(event(0), Event::None);
    assert_eq!(event(0x0001_0005), Event::Irq { die: 0, irq: 5 });
    assert_eq!(event(0x0101_0123), Event::Irq { die: 1, irq: 0x123 });
    assert_eq!(event(0x0004_0001), Event::IpiOther);
    assert_eq!(event(0x0004_0002), Event::IpiSelf);
    assert_eq!(event(0x0004_0003), Event::Unknown(0x0004_0003));
    assert_eq!(event(0x0000_0007), Event::Unknown(7), "type 0 is software's, never read");
    assert_eq!(event(0x0002_0001), Event::Unknown(0x0002_0001));
}

#[test]
fn a_fast_ipi_is_local_only_within_the_cluster() {
    let own = 0x0000_0102; // cluster 1, cpu 2
    assert_eq!(fast_ipi(own, 0x0000_0105, true), FastIpi::Local(5));
    assert_eq!(fast_ipi(own, 0x0000_0105, false), FastIpi::Global(5 | (1 << 16)));
    assert_eq!(fast_ipi(own, 0x0000_0003, true), FastIpi::Global(3));
    assert_eq!(fast_ipi(own, 0x0000_0203, true), FastIpi::Global(3 | (2 << 16)));
    // The other bits of MPIDR (MT, U, Aff2 and up) never reach the request.
    assert_eq!(fast_ipi(own, 0x8100_0001_4003_0203, true), FastIpi::Global(3 | (2 << 16)));
    for target in [0u64, 0xff, 0xffff, 0x0001_00ff_ffff] {
        let v = match fast_ipi(0, target, false) {
            FastIpi::Global(v) => v,
            FastIpi::Local(_) => unreachable!(),
        };
        assert_eq!(v & !0x00ff_00ff, 0, "only CPU and cluster fields are set");
    }
}
