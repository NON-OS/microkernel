// NONOS Operating System (AGPL-3.0-or-later)
//! Placement and reading edges: no room above top, overflow, segment writes
//! inside the footprint, single bit flips, and the rule order of the loader.

use super::*;

#[test]
fn refuses_when_everything_above_top_is_in_use() {
    assert!(place(&layout(), TOP, RAM, RAM_END, &[(TOP, RAM_END - TOP)]).is_none());
}

#[test]
fn refuses_on_overflow_instead_of_wrapping() {
    assert!(place(&layout(), u64::MAX - 0x10, 0, u64::MAX, &[]).is_none());
    assert!(place(&layout(), TOP, RAM, u64::MAX, &[(TOP, u64::MAX - TOP)]).is_none());
}

#[test]
fn writes_each_segment_at_its_offset_from_the_load() {
    let l = layout();
    let p = place(&l, TOP, RAM, RAM_END, &[]).unwrap();
    let w: Vec<_> = writes(&l, &p).collect();
    assert_eq!(w, vec![(p.load, 0x1000, 0x100, 0), (p.load + 0x1000, 0x2000, 0x100, 0x1000)]);
    // Every byte written or zeroed lies inside [load, end).
    for (to, _, file, zero) in w {
        assert!(to >= p.load && to + file + zero <= p.end);
    }
}

#[test]
fn every_rule_refuses_every_single_bit_flip_of_the_type_or_machine() {
    // e_type and e_machine: no other value but the good one reads.
    for at in 16..20 {
        for bit in 0..8 {
            let mut b = good();
            b[at] ^= 1 << bit;
            assert!(read(&b).is_err(), "byte {at} bit {bit}");
        }
    }
}

#[test]
fn the_size_rule_comes_before_the_route_as_in_the_loader() {
    // The loader validate_elf bounds the span before load_kernel routes
    // the image, so a too-large ET_EXEC is a size refusal, not a route one.
    let b = elf(
        2,
        183,
        TEXT,
        &[
            (PT_LOAD, R | X, 0x1000, TEXT, 0, 0x100, 0x100),
            (PT_LOAD, R | W, 0x1000, TEXT + MAX_KERNEL_SIZE, 0, 0, 1),
        ],
        0x1000,
        Some(0x1000),
        0x1100,
    );
    assert_eq!(read(&b), Err(Unplaceable::Size));
}

#[test]
fn an_empty_range_inside_the_footprint_is_ignored() {
    let p = place(&layout(), TOP, RAM, RAM_END, &[(TOP + TEXT + 0x100, 0)]).unwrap();
    assert_eq!(p.block, TOP);
}

#[test]
fn the_execute_window_takes_a_kernel_over_what_carried_it() {
    // CTXR D as the M5 read it on 11 December 2026, the stage at its start
    // with a 100 MiB image after it. Beside the image there is no room for
    // the kernel read from it; over it there is.
    const MIB: u64 = 1 << 20;
    let (ram, lo, hi) = (0x100_0000_0000, 0x100_0577_0000, 0x100_0EA5_7000);
    let (stage, image) = ((lo, 2 * MIB), (lo + 2 * MIB, 100 * MIB));
    let l = Layout { footprint: 100 * MIB, ..layout() };
    assert!(place(&l, lo, ram, hi, &[stage, image]).is_none());
    let p = place(&l, lo, ram, hi, &[stage]).unwrap();
    assert!(p.block >= stage.0 + stage.1 && p.end <= hi);
}
