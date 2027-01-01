// NONOS Operating System (AGPL-3.0-or-later)
//! Register windows that run past the top of the address space, and core
//! registers off their boundary, which the stage could not read.

use super::*;

/// The M5 tree with `/arm-io` mapped so the AIC starts `below` bytes under
/// the top of the address space.
fn aic_below_the_top(below: u64) -> N {
    let mut t = m5_tree();
    let parent = u64::MAX - below - 0x1_7100_0000;
    set(at(&mut t, &["arm-io"]), "ranges", u64s(&[0, parent, 0x3_f000_0000]));
    t
}

#[test]
fn a_window_past_the_top_of_the_address_space_is_refused() {
    let t = aic_below_the_top(0xffff);
    assert_eq!(read(&t).err(), Some(MachineError::Adt(AdtError::Untranslatable)));
    let m = read(&aic_below_the_top(0x1c_c000)).expect("a window ending at the top");
    assert_eq!(m.aic.base + m.aic.size, u64::MAX);
}

#[test]
fn core_registers_off_their_boundary_are_refused() {
    for off in [1, 4] {
        let mut t = m5_tree();
        set(at(&mut t, &["cpus", "cpu0"]), "cpu-impl-reg", u64s(&[0x2_1005_0000 + off, 0x9010]));
        assert_eq!(read(&t).err(), Some(MachineError::BadCpus), "off by {off}");
    }
}
