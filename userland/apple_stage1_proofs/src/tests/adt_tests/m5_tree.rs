// NONOS Operating System (AGPL-3.0-or-later)
//! An M5-shaped ADT read by path, `reg` carried through `/arm-io` ranges
//! only when one window holds the whole range, a placeholder length read
//! without its flag, and every truncation refused.

use super::*;

#[test]
fn an_m5_tree_reads_by_path() {
    let blob = m5();
    let adt = Adt::new(&blob).unwrap();
    assert_eq!(adt.root().name(), b"device-tree");
    assert!(adt.root().is_compatible("Mac17,3"));
    let chosen = adt.path("/chosen").unwrap();
    assert_eq!(chosen.u64("dram-base").unwrap(), 0x100_0000_0000);
    assert_eq!(chosen.u64("dram-size").unwrap(), 24 << 30);
    let aic = adt.path("/arm-io/aic").unwrap();
    assert!(aic.is_compatible("aic,3"));
    assert!(!aic.is_compatible("aic"), "compatible matches whole strings only");
    assert_eq!(aic.u64("aic-iack-offset").unwrap(), 0x4_0000);
    let cpus: Vec<_> = adt.path("/cpus").unwrap().children().collect();
    assert_eq!(cpus.len(), 2);
    assert_eq!(cpus[1].u32("reg").unwrap(), 0x100);
    assert_eq!(cpus[1].prop("state").unwrap(), b"running\0");
    assert!(adt.path("/arm-io/nothing").is_none());
    assert!(adt.path("/chosen/aic").is_none());
}

#[test]
fn reg_is_carried_through_arm_io_ranges() {
    let blob = m5();
    let adt = Adt::new(&blob).unwrap();
    let aic = Lineage::<8>::of(&adt, "/arm-io/aic").unwrap();
    assert_eq!(aic.reg(0), Ok((0x3_8100_0000, 0x1c_c000)));
    let pmgr = Lineage::<8>::of(&adt, "/arm-io/pmgr").unwrap();
    assert_eq!(pmgr.reg(0), Ok((0x3_8070_0000, 0xd_0000)));
    assert_eq!(pmgr.reg(1), Ok((0x3_8828_0000, 0x8_0000)));
    assert_eq!(pmgr.reg(2), Err(AdtError::BadValue), "past the last entry");
    // Inside no window: refused, never passed through untranslated.
    let stray = Lineage::<8>::of(&adt, "/arm-io/stray").unwrap();
    assert_eq!(stray.reg(0), Err(AdtError::Untranslatable));
}

#[test]
fn a_window_must_hold_the_whole_range() {
    let mut tree = m5();
    // Same tree, the size of AIC made to run past the end of the first window.
    let at = tree.windows(8).position(|w| w == 0x1c_c000u64.to_le_bytes()).unwrap();
    tree[at..at + 8].copy_from_slice(&0x2_8000_0000u64.to_le_bytes());
    let adt2 = Adt::new(&tree).unwrap();
    let aic = Lineage::<8>::of(&adt2, "/arm-io/aic").unwrap();
    assert_eq!(aic.reg(0), Err(AdtError::Untranslatable));
}

#[test]
fn a_placeholder_length_is_read_without_its_flag() {
    let mut tree = m5();
    // Set the top bit of the length of dram-base, as iBoot marks a placeholder.
    let name = tree.windows(9).position(|w| w == b"dram-base").unwrap();
    let len_at = name + 32;
    tree[len_at + 3] |= 0x80;
    let adt = Adt::new(&tree).unwrap();
    assert_eq!(adt.path("/chosen").unwrap().u64("dram-base").unwrap(), 0x100_0000_0000);
}

#[test]
fn every_truncation_is_refused() {
    let blob = m5();
    for len in 0..blob.len() {
        assert!(Adt::new(&blob[..len]).is_err(), "a tree cut to {len} bytes was accepted");
    }
}
