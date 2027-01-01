// NONOS Operating System (AGPL-3.0-or-later)
//! The region the shared buffer of the SMC lies in, from `iop-smc-nub` to the
//! finder of the kernel, used as it is; one in RAM, of parts of pages, of no
//! length or past the end of the addresses is left out, and the SMC stays.

use super::adt_dart_tests::adt_with;
use super::kernel_tree_tests::PLAN;
use crate::adt::Adt;
use crate::arch::fdt::find::smc::{find, region};
use crate::arch::fdt::parser::Fdt;
use crate::fixture::*;
use crate::{kernel_tree, machine};

const ASC: u64 = 0x7c60_0000;

/// What the kernel finds: the ASC window and the region.
fn through(nub: Vec<(&'static str, Vec<u8>)>) -> (u64, Option<(u64, u64)>) {
    let props = vec![
        ("compatible", strs(&["iop,ascwrap-v6"])),
        ("device_type", strs(&["smc"])),
        ("reg", u64s(&[ASC, 0x8_8000])),
    ];
    let blob = adt_with(vec![node("smc", props, vec![node("iop-smc-nub", nub, vec![])])]);
    let m = machine::read(&Adt::new(&blob).unwrap()).unwrap();
    let (mut out, mut strings) = (vec![0u8; 16384], vec![0u8; 1024]);
    let len = kernel_tree::write(&m, &PLAN, &mut out, &mut strings).unwrap();
    let fdt = Fdt::from_bytes(&out[..len]).unwrap();
    (find(&fdt).unwrap().unwrap().1, region(&fdt).unwrap())
}

fn named(base: u64, size: u64) -> Vec<(&'static str, Vec<u8>)> {
    vec![("region-base", u64s(&[base])), ("region-size", u64s(&[size]))]
}

#[test]
fn the_region_goes_to_the_kernel_as_the_adt_has_it() {
    let m5 = (0x3_8de0_0000, 0x12_0000);
    assert_eq!(through(named(m5.0, m5.1)), (0x8_8000, Some(m5)));
}

#[test]
fn a_region_out_of_form_is_left_out_and_the_smc_stays() {
    let blob = adt_with(vec![]);
    let m = machine::read(&Adt::new(&blob).unwrap()).unwrap();
    let (ram, size) = (m.dram_base, m.dram_size);
    for (base, len) in [
        (0x3_8de0_0000, 0),
        (0x3_8de0_1000, 0x12_0000),
        (0x3_8de0_0000, 0x12_1000),
        (!0x3fff, 0x8000),
        (ram, 0x4000),
        (ram - 0x4000, 0x8000),
        (ram + size - 0x4000, 0x4000),
    ] {
        assert_eq!(through(named(base, len)), (0x8_8000, None), "{base:#x} {len:#x}");
    }
    assert_eq!(through(named(ram - 0x4000, 0x4000)).1, Some((ram - 0x4000, 0x4000)));
    assert_eq!(through(vec![("region-base", u64s(&[0x3_8de0_0000]))]).1, None);
}
