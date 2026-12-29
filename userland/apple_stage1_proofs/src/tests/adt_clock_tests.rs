// NONOS Operating System (AGPL-3.0-or-later)
//! The clock of the M5 found in an ADT laid out as its own, and nothing
//! found when any part of it is another.

use super::adt_dart_tests::adt_with;
use crate::adt::Adt;
use crate::adt_clock::find;
use crate::fixture::*;
use crate::wall_clock::Clock;

const IO: u64 = 0x2_1000_0000;

type Props = Vec<(&'static str, Vec<u8>)>;

fn words(w: &[u32]) -> Vec<u8> {
    w.iter().flat_map(|w| w.to_le_bytes()).collect()
}

fn bus() -> Props {
    let reg = u64s(&[0x1_7871_4000, 0x4000, 0x1_7870_4000, 0x4000, 0x1_7870_0000, 0x4000]);
    vec![
        ("compatible", strs(&["aapl,spmi"])),
        ("gen", words(&[4])),
        ("interrupts", words(&[0x100, 0x101])),
        ("reg", reg),
    ]
}

fn chip() -> Props {
    vec![
        ("compatible", strs(&["pmu,spmi", "pmu,abbey"])),
        ("reg", words(&[0xe, 3, 0, 0x400, 0, 0])),
        ("info-rtc", words(&[0x2002])),
        ("info-clock_offset", words(&[0x2100, 6])),
    ]
}

fn found(bus: Props, chip: Props) -> Option<Clock> {
    let blob = adt_with(vec![node("nub-spmi0", bus, vec![node("pmu-main", chip, vec![])])]);
    find(&Adt::new(&blob).unwrap())
}

fn with(mut props: Props, name: &str, value: Vec<u8>) -> Props {
    props.iter_mut().find(|p| p.0 == name).expect("a property the M5 has").1 = value;
    props
}

#[test]
fn the_clock_of_the_m5_is_found() {
    let window = (IO + 0x1_7871_4000, 0x4000);
    let want = Clock { window, device: 0xe, counter: 0x2002, offset: 0x2100 };
    assert_eq!(found(bus(), chip()), Some(want));
}

#[test]
fn a_controller_of_another_kind_is_not_taken() {
    for (name, value) in [
        ("compatible", strs(&["spmi"])),
        ("gen", words(&[3])),
        ("gen", words(&[4, 0])),
        ("interrupts", words(&[0x120])),
        ("interrupts", vec![]),
        ("reg", u64s(&[0x1_7871_4000, 0x620])),
        ("reg", u64s(&[0x1_7871_4002, 0x4000])),
    ] {
        assert_eq!(found(with(bus(), name, value.clone()), chip()), None, "{name} {value:x?}");
    }
}

#[test]
fn a_chip_of_another_layout_is_not_taken() {
    for (name, value) in [
        ("compatible", strs(&["pmu,abbey"])),
        ("reg", words(&[0x10])),
        ("reg", vec![0xe]),
        ("info-rtc", words(&[0x1_2002])),
        ("info-rtc", vec![2, 0x20]),
        ("info-clock_offset", words(&[0x2100, 5])),
        ("info-clock_offset", words(&[0x1_2100, 6])),
        ("info-clock_offset", words(&[0x2100])),
    ] {
        assert_eq!(found(bus(), with(chip(), name, value.clone())), None, "{name} {value:x?}");
    }
}
