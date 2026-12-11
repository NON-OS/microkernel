// NONOS Operating System (AGPL-3.0-or-later)
//! An M5 read whole, and refusal of missing RAM and of an unknown AIC or one
//! whose event register lies outside its window.

use super::*;

#[test]
fn an_m5_is_read_whole() {
    let m = read(&m5_tree()).unwrap();
    assert_eq!(m.chip, 0x8142);
    assert_eq!((m.dram_base, m.dram_size), (0x100_0000_0000, 24 << 30));
    assert_eq!(m.aic.revision, 3);
    assert_eq!((m.aic.base, m.aic.size), (0x3_8100_0000, 0x1c_c000));
    assert_eq!(m.aic.event, 0x3_8104_0000);
    assert_eq!(m.pmgr, (0x3_8070_0000, 0xd_0000));
    assert_eq!(m.uart, Some((0x3_a520_0000, 0x4000)));
    assert_eq!(m.cpu_count, 2);
    let (e0, p0) = (m.cpus[0].unwrap(), m.cpus[1].unwrap());
    assert_eq!(
        (e0.mpidr, e0.cluster, e0.core, e0.impl_reg, e0.boot),
        (0, 0, 0, 0x2_1005_0000, false)
    );
    assert_eq!(
        (p0.mpidr, p0.cluster, p0.core, p0.impl_reg, p0.boot),
        (0x100, 1, 0, 0x2_1105_0000, true)
    );
}

#[test]
fn ram_must_be_given() {
    let mut t = m5_tree();
    at(&mut t, &["chosen"]).props.retain(|p| p.0 != "dram-size");
    assert_eq!(read(&t).err(), Some(MachineError::NoRam));
    let mut t = m5_tree();
    set(at(&mut t, &["chosen"]), "dram-size", u64s(&[0]));
    assert_eq!(read(&t).err(), Some(MachineError::NoRam));
    let mut t = m5_tree();
    set(at(&mut t, &["chosen"]), "dram-base", u64s(&[u64::MAX]));
    assert_eq!(read(&t).err(), Some(MachineError::NoRam));
}

#[test]
fn only_a_known_aic_with_its_event_register_inside_is_taken() {
    let mut t = m5_tree();
    set(at(&mut t, &["arm-io", "aic"]), "compatible", strs(&["aic,9"]));
    assert_eq!(read(&t).err(), Some(MachineError::NoAic));
    let mut t = m5_tree();
    set(at(&mut t, &["arm-io", "aic"]), "aic-iack-offset", u64s(&[0x1c_bffd]));
    assert_eq!(
        read(&t).err(),
        Some(MachineError::NoAic),
        "an event register running out of the window"
    );
    let mut t = m5_tree();
    set(at(&mut t, &["arm-io", "aic"]), "aic-iack-offset", u64s(&[0x1c_bffc]));
    assert_eq!(
        read(&t).unwrap().aic.event,
        0x3_8100_0000 + 0x1c_bffc,
        "the last word of the window"
    );
    let mut t = m5_tree();
    at(&mut t, &["arm-io", "aic"]).props.retain(|p| p.0 != "aic-iack-offset");
    assert_eq!(read(&t).err(), Some(MachineError::NoAic));
    // AIC1 reads events from its core window and has no offset to give.
    let mut t = m5_tree();
    let aic = at(&mut t, &["arm-io", "aic"]);
    set(aic, "compatible", strs(&["aic,1"]));
    aic.props.retain(|p| p.0 != "aic-iack-offset");
    let m = read(&t).unwrap();
    assert_eq!((m.aic.revision, m.aic.event), (1, m.aic.base));
}
