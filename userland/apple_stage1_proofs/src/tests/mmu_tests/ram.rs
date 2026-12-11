// NONOS Operating System (AGPL-3.0-or-later)
//! The identity map of the stage: RAM as Normal inner shareable 1 GiB blocks, the
//! rest Device and execute-never, and the alignment of RAM and reach checked.

use super::*;

#[test]
fn an_m5s_ram_is_normal_and_the_rest_device() {
    let (mut l0, mut l1) = tables();
    assert_eq!(build(BASE, SIZE, &mut l0, &mut l1, l1_pa), Ok(3));
    for s in 0..3 {
        assert_eq!(l0[s], l1_pa(s) | 0b11, "slot {s} is a table");
        for g in 0..ENTRIES {
            let pa = (s * ENTRIES + g) as u64 * GIB;
            let e = l1[s][g];
            assert_eq!(e & 0x0000_ffff_c000_0000, pa, "one to one at {pa:#x}");
            assert_eq!(e & 0b11, 0b01, "a valid block");
            assert_ne!(e & (1 << 10), 0, "access flag");
            let ram = (BASE..BASE + SIZE).contains(&pa);
            assert_eq!((e >> 2) & 0b111, u64::from(ram), "attribute index at {pa:#x}");
            let (sh, xn) = if ram { (0b11, 0b00) } else { (0b00, 0b11) };
            assert_eq!((e >> 8) & 0b11, sh, "RAM inner shareable, at {pa:#x}");
            assert_eq!((e >> 53) & 0b11, xn, "PXN and UXN only off RAM, at {pa:#x}");
        }
    }
    assert!(l0[3..].iter().all(|e| *e == 0), "nothing past the last slot RAM reaches");
}

#[test]
fn ram_must_be_whole_gigabytes_inside_the_tables() {
    let (mut l0, mut l1) = tables();
    assert_eq!(build(BASE + 0x20_0000, SIZE, &mut l0, &mut l1, l1_pa), Err(MapError::RamUnaligned));
    assert_eq!(build(BASE, SIZE - 0x1000, &mut l0, &mut l1, l1_pa), Err(MapError::RamUnaligned));
    assert_eq!(build(BASE, 0, &mut l0, &mut l1, l1_pa), Err(MapError::RamUnaligned));
    let top = (SLOTS as u64) * ENTRIES as u64 * GIB;
    assert_eq!(
        build(top - GIB, GIB, &mut l0, &mut l1, l1_pa),
        Ok(SLOTS),
        "the last gigabyte the tables hold"
    );
    assert_eq!(build(top, GIB, &mut l0, &mut l1, l1_pa), Err(MapError::RamTooHigh));
    assert_eq!(build(u64::MAX - GIB + 1, GIB, &mut l0, &mut l1, l1_pa), Err(MapError::RamTooHigh));
}

#[test]
fn ram_low_in_the_first_slot_needs_one_table() {
    let (mut l0, mut l1) = tables();
    // Built over tables a larger map left behind: nothing of it survives.
    assert_eq!(build(BASE, SIZE, &mut l0, &mut l1, l1_pa), Ok(3));
    assert_eq!(build(GIB, GIB, &mut l0, &mut l1, l1_pa), Ok(1));
    assert_eq!((l1[0][1] >> 2) & 0b111, 1);
    assert_eq!((l1[0][0] >> 2) & 0b111, 0);
    assert!(l0[1..].iter().all(|e| *e == 0));
}
