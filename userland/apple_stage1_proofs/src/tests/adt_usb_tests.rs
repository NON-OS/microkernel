// NONOS Operating System (AGPL-3.0-or-later)
//! The USB-C ports of the M5, read from an ADT laid out as
//! docs/hardware/apple-m5-j813-adt.tsv has it: taken only with every known
//! window where it is known to be, and with lists of whole entries.

use super::adt_dart_m5_tests::RANGES;
use crate::adt::{Adt, AdtError};
use crate::adt_usb::*;
use crate::fixture::*;

/// The windows of port 0 as the tree has them, the last three made up.
const PHY_REG: [u64; 8] = [
    0x4_02a9_0000,
    0x4000,
    0x4_0280_0000,
    0x4000,
    0x4_0300_0000,
    0x5_8000,
    0x4_0000_0000,
    0x100_0000,
];
#[rustfmt::skip]
const DRD_REG: [u64; 18] = [
    0x4_0228_0000, 0x1_1800, 0x4_0220_0000, 0x4000, 0x4_0228_c000, 0x5800,
    0x4_02a8_4000, 0x4000, 0x4_0280_0000, 0x4000, 0x4_02a8_0000, 0x4000,
    0x4_0281_0000, 0x4000, 0x4_0282_0000, 0x8000, 0x4_0283_0000, 0x4000,
];

fn reg(words: &[u64], port: u64) -> Vec<u8> {
    let moved = |(i, w): (usize, &u64)| if i % 2 == 0 { w + port * 0x800_0000 } else { *w };
    u64s(&words.iter().enumerate().map(moved).collect::<Vec<_>>())
}

/// The PHY and the controller of one port.
fn nodes(port: u64) -> [N; 2] {
    let lists = |names: &[&'static str]| names.iter().map(|n| (*n, vec![7; ENTRY])).collect();
    let make = |name: &str, kind, words: &[u64], mut props: Vec<(&'static str, Vec<u8>)>| {
        props.extend([("compatible", strs(&[kind])), ("reg", reg(words, port))]);
        node(&format!("{name}{port}"), props, vec![])
    };
    [
        make("atc-phy", "atc-phy,t8142", &PHY_REG, lists(&PHY_LISTS)),
        make("usb-drd", "usb-drd,t8142", &DRD_REG, lists(&DRD_LISTS)),
    ]
}

fn read(children: Vec<N>, port: usize) -> Option<Result<Port, UsbError>> {
    let mut tree = m5_tree();
    let io = at(&mut tree, &["arm-io"]);
    set(io, "ranges", u64s(&RANGES));
    io.children.extend(children);
    let blob = bytes(&tree);
    find(&Adt::new(&blob).unwrap(), port)
}

/// Port 1 with its PHY (0) or its controller (1) changed.
fn edited(which: usize, edit: impl Fn(&mut N)) -> Result<Port, UsbError> {
    let mut port = nodes(1);
    edit(&mut port[which]);
    read(port.to_vec(), 1).unwrap()
}

#[test]
fn both_ports_of_the_m5_are_taken() {
    let all = || nodes(0).into_iter().chain(nodes(1)).collect::<Vec<_>>();
    for port in 0..2 {
        let by = port as u64 * 0x800_0000;
        let rest = [(0x4_0281_0000, 0x4000), (0x4_0282_0000, 0x8000), (0x4_0283_0000, 0x4000)];
        let rest = rest.map(|(base, len)| (base + by, len));
        assert_eq!(read(all(), port), Some(Ok(Port { rest, lists: 13 })));
    }
    assert_eq!(read(all(), 2), None);
    assert_eq!(read(nodes(0).to_vec(), 1), None, "a machine without one");
}

#[test]
fn another_kind_or_half_a_port_is_refused() {
    for which in 0..2 {
        let other = |n: &mut N| set(n, "compatible", strs(&["usb-drd,t8132", "atc-phy,t8132"]));
        assert_eq!(edited(which, other), Err(UsbError::Kind));
        assert_eq!(read(vec![nodes(1)[which].clone()], 1), Some(Err(UsbError::Kind)));
    }
}

#[test]
fn a_known_window_moved_resized_or_missing_is_refused() {
    for (which, words, known, first) in [(0, &PHY_REG[..], 4, 0), (1, &DRD_REG[..], 6, 4)] {
        for at in 0..known {
            for word in [2 * at, 2 * at + 1] {
                let mut w = words.to_vec();
                w[word] -= 0x800;
                let got = edited(which, |n| set(n, "reg", reg(&w, 1)));
                let off = Err(UsbError::Adt(AdtError::Untranslatable));
                assert!(got == Err(UsbError::Window(first + at)) || got == off, "{at} {got:?}");
            }
        }
        for at in 0..words.len() / 2 {
            let got = edited(which, |n| set(n, "reg", reg(&words[..2 * at], 1)));
            assert_eq!(got, Err(UsbError::Window(first + at)));
        }
    }
}

#[test]
fn a_window_outside_the_bus_is_refused() {
    let mut w = DRD_REG;
    w[16] = 0x3f_0000_0000;
    let got = edited(1, |n| set(n, "reg", reg(&w, 1)));
    assert_eq!(got, Err(UsbError::Adt(AdtError::Untranslatable)));
}

#[test]
fn a_list_is_whole_entries_and_only_the_phy_must_have_its_own() {
    for (i, name) in PHY_LISTS.into_iter().chain(DRD_LISTS).enumerate() {
        let (which, must) = (usize::from(i >= 2), i < 2);
        for bad in [ENTRY - 1, ENTRY + 4, LIST_MAX + ENTRY] {
            let got = edited(which, |n| set(n, name, vec![0; bad]));
            assert_eq!(got, Err(UsbError::List(i)), "{name} of {bad} bytes");
        }
        assert!(edited(which, |n| set(n, name, vec![0; LIST_MAX])).is_ok());
        let gone = edited(which, |n| n.props.retain(|p| p.0 != name));
        let want = if must { Err(UsbError::List(i)) } else { Ok(12) };
        assert_eq!(gone.map(|p| p.lists), want, "{name} missing");
    }
}

/// The names as the tree of macOS 26.7.3 has them on `usb-drd0`. Two more
/// lists there have entries of another length and are not read.
#[test]
fn the_lists_of_the_m5_are_counted_by_their_names() {
    let seen = [
        "tunable_AUSBC_DEBUG_DEFAULT",
        "tunable_BULK_FABRIC_DEFAULT",
        "tunable_DRD_USB31_CFG_HOST",
        "tunable_DRD_USB31_DBG_DEFAULT",
        "tunable_DRD_USB31_GBL_DEFAULT",
        "tunable_DRD_USB31_GBL_HOST",
        "tunable_LINK_REGS_DEFAULT",
        "tunable_PIPE_HANDLER_DEFAULT",
    ];
    let as_seen = |n: &mut N| {
        n.props.retain(|p| !DRD_LISTS.contains(&p.0));
        n.props.extend(seen.map(|name| (name, vec![7; ENTRY])));
    };
    assert_eq!(edited(1, as_seen).map(|p| p.lists), Ok(PHY_LISTS.len() + seen.len()));
}
