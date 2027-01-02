// NONOS Operating System (AGPL-3.0-or-later)
//! The shortest windows that hold every register the kernel reaches: taken
//! at that length, and one byte less is refused. So is a FIFO larger than
//! any, and a power domain is left without a register by one flag alone.

use super::adt_dart_tests::adt_with;
use super::adt_power_tree::{devices, read, regs, tree, ALL, USB};
use crate::adt::Adt;
use crate::adt_mtp::{find as mtp, MtpError};
use crate::fixture::*;
use crate::{kernel_tree_smc, kernel_tree_wdt};

fn dock(config: u64, data: u64, fifo: u32) -> Option<MtpError> {
    let asc = node(
        "mtp",
        vec![
            ("compatible", strs(&["iop,ascwrap-v6"])),
            ("reg", u64s(&[0x7460_0000, 0xc000])),
            ("iommu-parent", u32v(0xef)),
        ],
        vec![],
    );
    let windows = [(0, 4), (0x14000, 4), (0x30000, config), (0x34000, data), (0x28000, 4)];
    let windows = windows.into_iter().chain([(0x2c000, 4)]);
    let reg: Vec<u64> = windows.flat_map(|(at, len)| [0x74b0_0000 + at, len]).collect();
    let props = vec![
        ("compatible", strs(&["dockchannel,t8002"])),
        ("reg", u64s(&reg)),
        ("fifo-size", u32v(fifo)),
    ];
    let transport = node("mtp-transport", vec![("iommu-parent", u32v(0xef))], vec![]);
    let blob = adt_with(vec![asc, node("dockchannel-mtp", props, vec![transport])]);
    mtp(&Adt::new(&blob).unwrap()).unwrap().err()
}

#[test]
fn the_dockchannel_of_mtp() {
    assert_eq!(dock(0x8, 0x30, 0x1_0000), None);
    assert_eq!(dock(0x7, 0x30, 0x1_0000), Some(MtpError::Layout));
    assert_eq!(dock(0x8, 0x2f, 0x1_0000), Some(MtpError::Layout));
    for fifo in [0, 0x1_0001] {
        assert_eq!(dock(0x8, 0x30, fifo), Some(MtpError::Fifo));
    }
}

#[test]
fn the_watchdog_and_the_smc() {
    let one = |name, compatible, len| {
        let props = vec![
            ("compatible", strs(&[compatible])),
            ("device_type", strs(&["smc"])),
            ("reg", u64s(&[0x7000_0000, len])),
        ];
        adt_with(vec![node(name, props, vec![])])
    };
    for (len, taken) in [(0x20, true), (0x1f, false)] {
        let blob = one("wdt", "wdt,s5l8960x", len);
        let adt = Adt::new(&blob).unwrap();
        assert_eq!(kernel_tree_wdt::find(&adt).is_some(), taken, "{len:#x}");
        assert_eq!(kernel_tree_wdt::ctrl(&adt).is_some(), taken, "{len:#x}");
    }
    for (len, taken) in [(0xc000, true), (0xbfff, false)] {
        let blob = one("smc", "iop,ascwrap-v6", len);
        assert_eq!(kernel_tree_smc::find(&Adt::new(&blob).unwrap()).is_some(), taken, "{len:#x}");
    }
}

#[test]
fn only_its_own_flag_takes_the_register_of_a_power_domain() {
    let with = |flags| {
        let mut all = ALL;
        all[3].0 = flags;
        regs(&read(&tree(devices(&all, false), "ps-regs", &[0x22], &[]))[USB]).unwrap().len()
    };
    assert_eq!((with(0), with(0xef), with(0x10)), (3, 3, 2));
}
