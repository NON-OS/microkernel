// NONOS Operating System (AGPL-3.0-or-later)
//! The partition types the installer writes are the ones the kernel looks
//! for: each GUID, in on-disk order, is the constant in the kernel source.

use crate::area::{Area, AREAS, OLD_DATA_TYPE};

const KERNEL: &str = include_str!("../../../../src/hardware/block_device/gpt/places.rs");

/// The sixteen bytes a GPT entry holds for `guid`: the first three fields
/// little-endian, the last two as written.
fn on_disk(guid: &str) -> Vec<u8> {
    let field = |s: &str| -> Vec<u8> {
        (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap()).collect()
    };
    let turned = |s: &str| field(s).into_iter().rev().collect::<Vec<u8>>();
    let f: Vec<&str> = guid.split('-').collect();
    [turned(f[0]), turned(f[1]), turned(f[2]), field(f[3]), field(f[4])].concat()
}

/// The bytes of the kernel constant `name`.
fn kernel(name: &str) -> Vec<u8> {
    let at = KERNEL.find(&format!("const {name}: [u8; 16] = [")).unwrap();
    let body = KERNEL[at..].split_once("= [").unwrap().1.split_once(']').unwrap().0;
    body.split(',')
        .filter_map(|b| b.trim().strip_prefix("0x"))
        .map(|b| u8::from_str_radix(b, 16).unwrap())
        .collect()
}

#[test]
fn the_kernel_finds_the_store_plan_and_data_by_the_types_written() {
    for (area, name) in
        [(Area::Store, "NONOS_STORE"), (Area::Plan, "NONOS_PLAN"), (Area::Data, "NONOS_DATA")]
    {
        assert_eq!(on_disk(area.kind()), kernel(name), "{name}");
    }
}

#[test]
fn each_type_names_one_area_and_the_old_one_is_never_written() {
    for a in AREAS {
        assert_eq!(Area::of(&a.kind().to_lowercase()), Some(a));
        assert_ne!(a.kind(), OLD_DATA_TYPE);
    }
    assert_eq!(Area::of(OLD_DATA_TYPE), Some(Area::Data));
    assert_eq!(Area::of("Apple_APFS"), None);
}
