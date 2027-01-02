// NONOS Operating System (AGPL-3.0-or-later)
//! The DART in front of each USB-C port of the M5, laid out as
//! docs/hardware/apple-m5-j813-adt.tsv has it: both instances are given for
//! the stream known, and anything else gives none.

use super::adt_dart_m5_tests::RANGES;
use super::adt_dart_tests::{dart_named, mapper};
use crate::adt::{Adt, AdtError};
use crate::adt_dart;
use crate::adt_usb_dart::{find, UsbDartError};
use crate::fixture::*;

type Found = Option<Result<[(u64, u64); 2], UsbDartError>>;

const KINDS: [&[u8; 4]; 4] = [b"DART", b"DART", b"PSWR", b"PSWR"];
#[rustfmt::skip]
const REG: [u64; 8] = [
    0x4_02f0_0000, 0xc000, 0x4_02f8_0000, 0xc000, 0x1_7040, 0x4000, 0x1_7880, 0x4000,
];

/// The DART and the controller of port `port`, its mapper 0x50 and up.
fn nodes(port: u64) -> [N; 2] {
    let name = 0x50 + port as u32;
    let mut dart =
        dart_named(&format!("dart-usb{port}"), 0, 4, Some(&KINDS), vec![mapper("m", name, 1)]);
    let mut reg = REG;
    reg[0] += port * 0x800_0000;
    reg[2] += port * 0x800_0000;
    set(&mut dart, "reg", u64s(&reg));
    [dart, node(&format!("usb-drd{port}"), vec![("iommu-parent", u32v(name))], vec![])]
}

fn blob(children: Vec<N>) -> Vec<u8> {
    let mut tree = m5_tree();
    let io = at(&mut tree, &["arm-io"]);
    set(io, "ranges", u64s(&RANGES));
    io.children.extend(children);
    bytes(&tree)
}

fn read(children: Vec<N>, port: usize) -> Found {
    find(&Adt::new(&blob(children)).unwrap(), port)
}

/// Port 1 with its DART (0) or its controller (1) changed.
fn edited(which: usize, edit: impl Fn(&mut N)) -> Found {
    let mut port = nodes(1);
    edit(&mut port[which]);
    read(port.to_vec(), 1)
}

#[test]
fn both_instances_are_given_for_each_port() {
    let all = || nodes(0).into_iter().chain(nodes(1)).collect::<Vec<_>>();
    let port0 = [(0x4_02f0_0000, 0xc000), (0x4_02f8_0000, 0xc000)];
    let port1 = [(0x4_0af0_0000, 0xc000), (0x4_0af8_0000, 0xc000)];
    assert_eq!((read(all(), 0), read(all(), 1)), (Some(Ok(port0)), Some(Ok(port1))));
    assert_eq!((read(all(), 2), read(nodes(0).to_vec(), 1)), (None, None));
    // They are units the kernel tree gets, under the names it gives them.
    let tree = blob(all());
    let darts = adt_dart::find(&Adt::new(&tree).unwrap()).unwrap();
    for (base, size) in port0.into_iter().chain(port1) {
        assert!(darts.units.contains(&Some(adt_dart::Dart { base, size })));
    }
}

#[test]
fn a_mapper_no_dart_has_or_two_have_gives_none() {
    let mapper_err = Some(Err(UsbDartError::Mapper));
    assert_eq!(edited(1, |n| n.props.retain(|p| p.0 != "iommu-parent")), mapper_err);
    assert_eq!(edited(1, |n| set(n, "iommu-parent", u32v(0x50))), mapper_err);
    assert_eq!(edited(0, |n| set(n, "compatible", strs(&["dart,t8020"]))), mapper_err);
    assert_eq!(edited(0, |n| set(&mut n.children[0], "compatible", strs(&["other"]))), mapper_err);
    let twin = |n: &mut N| n.children.push(mapper("twin", 0x51, 1));
    assert_eq!(edited(0, twin), Some(Err(UsbDartError::Shared)));
}

#[test]
fn a_dart_of_other_windows_gives_none() {
    let kinds: [&[&[u8; 4]]; 5] = [
        &[b"DART", b"PSWR", b"PSWR", b"PSWR"],
        &[b"PSWR", b"DART", b"DART", b"PSWR"],
        &[b"DART", b"DART", b"DART", b"PSWR"],
        &[b"DART"],
        &[],
    ];
    for kinds in kinds {
        let other = dart_named("x", 0, 4, Some(kinds), vec![]);
        let instance = other.props.iter().find(|p| p.0 == "instance").unwrap().1.clone();
        let got = edited(0, |n| set(n, "instance", instance.clone()));
        assert_eq!(got, Some(Err(UsbDartError::Instance)), "{kinds:?}");
    }
    let odd = |n: &mut N| n.props.iter_mut().for_each(|p| p.1.truncate(63));
    assert_eq!(edited(0, odd), Some(Err(UsbDartError::Instance)));
}

#[test]
fn an_instance_moved_or_resized_gives_none() {
    for word in 0..4 {
        let mut reg = REG;
        reg[0] += 0x800_0000;
        reg[2] += 0x800_0000;
        reg[word] -= 0x4000;
        let got = edited(0, |n| set(n, "reg", u64s(&reg)));
        assert_eq!(got, Some(Err(UsbDartError::Window(word / 2))), "{word}");
    }
    let short = edited(0, |n| set(n, "reg", u64s(&REG[..0])));
    assert_eq!(short, Some(Err(UsbDartError::Adt(AdtError::BadValue))));
}

#[test]
fn another_stream_gives_none() {
    for stream in [0, 2, 14, 257] {
        let got = edited(0, |n| set(&mut n.children[0], "reg", u32v(stream)));
        assert_eq!(got, Some(Err(UsbDartError::Stream(stream))));
    }
}
