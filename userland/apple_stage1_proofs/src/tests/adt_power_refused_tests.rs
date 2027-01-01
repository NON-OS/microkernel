// NONOS Operating System (AGPL-3.0-or-later)
//! Power domains that read wrongly: the device that names them says why, and
//! the other keeps its own.

use super::adt_power_tree::*;
use crate::adt_power::*;
use crate::fixture::*;

#[test]
fn a_device_read_wrongly_says_why_and_the_other_keeps_its_own() {
    let bad = |all: [Dev; 5], usb: &[u32]| {
        let p = read(&tree(devices(&all, false), "ps-regs", usb, &[7]));
        assert_eq!(regs(&p[PCIE]), Ok(vec![FIRST + 0x100 + 8]), "the other");
        p[USB].unwrap_err()
    };
    let with = |f: fn(&mut Dev)| {
        let mut all = ALL;
        f(&mut all[3]);
        all
    };
    assert_eq!(bad(ALL, &[]), PowerError::Absent);
    assert_eq!(bad(ALL, &[0x99]), PowerError::NoDomain, "no such id");
    assert_eq!(bad(ALL, &[0]), PowerError::NoDomain, "id zero");
    assert_eq!(bad(ALL, &[0x1000_0022]), PowerError::Gates, "the second die");
    assert_eq!(bad(with(|d| d.2[1] = 0x77), &[0x22]), PowerError::NoDomain, "no such parent");
    assert_eq!(bad(with(|d| d.4 = 2), &[0x22]), PowerError::Register, "no such block");
    let mut twice = ALL;
    twice[4].1 = 0x22;
    assert_eq!(bad(twice, &[0x22]), PowerError::NoDomain, "an id two entries have");
    twice[4].1 = 0;
    assert_eq!(bad(twice, &[0]), PowerError::NoDomain, "zero is no id, though an entry has it");
}

#[test]
fn a_register_outside_its_window_or_a_broken_table_is_refused() {
    let with = |name, value: Vec<u8>| {
        let mut t = m5_tree();
        at(&mut t, &["arm-io"]).children.push(gated("usb-drd0", &[0x22]));
        let pmgr = at(&mut t, &["arm-io", "pmgr"]);
        set(pmgr, "devices", devices(&ALL, true));
        set(pmgr, "ps-regs", words(&[0, 0x100, 0, 1, 0x4000, 0]));
        if name == "clock-gates" {
            set(at(&mut t, &["arm-io", "usb-drd0"]), name, value);
        } else {
            set(pmgr, name, value);
        }
        regs(&read(&bytes(&t))[USB]).map(|r| r.len())
    };
    // The second window is 0x8_0000 bytes and the register 40 into its block.
    let block = |at: u32| words(&[0, 0x100, 0, 1, at, 0]);
    assert_eq!(with("ps-regs", block(0x8_0000 - 44)), Ok(3), "the last word");
    assert_eq!(with("ps-regs", block(0x8_0000 - 40)), Err(PowerError::Register));
    assert_eq!(with("ps-regs", block(0x4002)), Err(PowerError::Register), "off a word");
    assert_eq!(with("ps-regs", words(&[0, 0, 0, 9, 0, 0])), Err(PowerError::Register), "window 9");
    assert_eq!(with("ps-regs", vec![0; 23]), Err(PowerError::BadTable));
    assert_eq!(with("ps-regs", vec![]), Err(PowerError::BadTable), "no blocks at all");
    assert_eq!(with("devices", vec![0; 47]), Err(PowerError::BadTable));
    assert_eq!(with("devices", vec![]), Err(PowerError::BadTable), "no table at all");
    assert_eq!(with("clock-gates", vec![0x22, 0, 0]), Err(PowerError::Gates), "three bytes");
}

#[test]
fn as_many_domains_as_a_device_has_room_for_and_no_more() {
    let chain: Vec<Dev> =
        (1..=20).map(|i| Dev(0, i, [if i < 20 { i + 1 } else { 0 }, 0], i as u8, 0, "D")).collect();
    let from = |first: u32| {
        let p = read(&tree(devices(&chain, false), "ps-regs", &[first], &[]));
        regs(&p[USB]).map(|r| r.len())
    };
    assert_eq!(from(20 - MAX_DOMAINS as u32 + 1), Ok(MAX_DOMAINS));
    assert_eq!(from(20 - MAX_DOMAINS as u32), Err(PowerError::TooMany));
}
