// NONOS Operating System (AGPL-3.0-or-later)
//! The watchdog read from an ADT laid out as the M5 (`wdt,t8142`,
//! `wdt,s5l8960x`, its first window 0x4000 long) and written into the
//! the tree of kernel as `apple,wdt` with that window; one of another kind or
//! too short a window is not written.

use super::adt_dart_tests::adt_with;
use crate::adt::Adt;
use crate::arch::fdt::find::wdt::find as kernel_wdt;
use crate::arch::fdt::parser::Fdt;
use crate::fixture::*;
use crate::kernel_tree;
use crate::kernel_tree_wdt::{ctrl, find, second_ctrl};
use crate::machine;

use super::kernel_tree_tests::PLAN;
const IO: u64 = 0x2_1000_0000;

fn wdt(compat: &[&str], len: u64) -> N {
    let reg = u64s(&[0x782b_0000, len, 0x782b_c230, 4]);
    node("wdt", vec![("compatible", strs(compat)), ("reg", reg)], vec![])
}

#[test]
fn the_watchdog_is_handed_to_the_kernel_with_its_window() {
    let blob = adt_with(vec![wdt(&["wdt,t8142", "wdt,s5l8960x"], 0x4000)]);
    let adt = Adt::new(&blob).unwrap();
    assert_eq!(find(&adt), Some((IO + 0x782b_0000, 0x4000)));
    let m = machine::read(&adt).unwrap();
    let (mut out, mut strings) = (vec![0u8; 16384], vec![0u8; 1024]);
    let len = kernel_tree::write(&m, &PLAN, &mut out, &mut strings).unwrap();
    let fdt = Fdt::from_bytes(&out[..len]).unwrap();
    let n = fdt.nodes().flatten().find(|n| n.name.starts_with(b"watchdog@")).expect("written");
    assert!(fdt.property(&n, b"compatible").unwrap().unwrap().compatible_matches(b"apple,wdt"));
    assert_eq!(fdt.mmio(&n, 0).unwrap(), Some((IO + 0x782b_0000, 0x4000)));
    assert_eq!(
        kernel_wdt(&fdt),
        Ok(Some((IO + 0x782b_0000, 0x4000))),
        "the kernel's finder reads it back"
    );
}

#[test]
fn a_watchdog_of_another_kind_or_too_small_a_window_is_not_written() {
    for w in [wdt(&["wdt,t9999"], 0x4000), wdt(&["wdt,s5l8960x"], 0x1c)] {
        let blob = adt_with(vec![w]);
        assert_eq!(find(&Adt::new(&blob).unwrap()), None);
    }
}

#[test]
fn the_control_register_iboot_arms_is_found_by_path_whatever_the_compatible() {
    for compat in [&["wdt,t8142", "wdt,s5l8960x"][..], &["wdt,t8142"][..]] {
        let blob = adt_with(vec![wdt(compat, 0x4000)]);
        assert_eq!(ctrl(&Adt::new(&blob).unwrap()), Some(IO + 0x782b_001c));
    }
    let short = adt_with(vec![wdt(&["wdt,t8142"], 0x1c)]);
    assert_eq!(ctrl(&Adt::new(&short).unwrap()), None, "no write past a short window");
    assert_eq!(ctrl(&Adt::new(&adt_with(vec![])).unwrap()), None, "none without a node");
    let mut odd = wdt(&["wdt,t8142"], 0x4000);
    set(&mut odd, "reg", u64s(&[0x782b_0002, 0x4000]));
    assert_eq!(ctrl(&Adt::new(&adt_with(vec![odd])).unwrap()), None, "no write off a register");
}

/// The watchdog of the M5 as its ADT lists it, its third window `len` bytes
/// at `at`, with `version` when there is one.
fn versioned(version: Option<u32>, at: u64, len: u64) -> Vec<u8> {
    let reg = u64s(&[0x782b_0000, 0x4000, 0x782b_c230, 4, at, len]);
    let mut props = vec![("compatible", strs(&["wdt,t8142"])), ("reg", reg)];
    if let Some(v) = version {
        props.push(("wdt-version", v.to_le_bytes().to_vec()));
    }
    adt_with(vec![node("wdt", props, vec![])])
}

#[test]
fn a_second_timer_is_cleared_only_in_the_versions_that_have_one() {
    let second = |v, at, len| second_ctrl(&Adt::new(&versioned(v, at, len)).unwrap());
    for v in [2, 3] {
        assert_eq!(second(Some(v), 0x782b_8008, 4), Some(IO + 0x782b_8008), "version {v}");
    }
    for v in [None, Some(0), Some(1), Some(4)] {
        assert_eq!(second(v, 0x782b_8008, 4), None, "version {v:?}");
    }
    assert_eq!(second(Some(3), 0x782b_8008, 3), None, "no write past a short window");
    assert_eq!(second(Some(3), 0x782b_800a, 4), None, "no write off a register");
    let without = adt_with(vec![node(
        "wdt",
        vec![
            ("reg", u64s(&[0x782b_0000, 0x4000, 0x782b_c230, 4])),
            ("wdt-version", 3u32.to_le_bytes().to_vec()),
        ],
        vec![],
    )]);
    let adt = Adt::new(&without).unwrap();
    assert_eq!((ctrl(&adt), second_ctrl(&adt)), (Some(IO + 0x782b_001c), None), "no third window");
}
