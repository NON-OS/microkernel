//! The SMC read from an ADT laid out as the M5 (`iop,ascwrap-v6`,
//! `device_type` `smc`, its ASC window 0x88000 long, then a 0x4000 and a
//! 0x100 window) and written into the tree of the kernel as `apple,smc` with the
//! ASC window alone; a node of another type, or a window too short for the
//! mailbox at +0x8000, is not written.

use super::adt_dart_tests::adt_with;
use crate::adt::Adt;
use crate::arch::fdt::find::smc::find as kernel_smc;
use crate::arch::fdt::parser::Fdt;
use crate::fixture::*;
use crate::kernel_tree::{self, Plan};
use crate::kernel_tree_smc::find;
use crate::machine;

const PLAN: Plan = Plan { reserved: (0x100_0000_0000, 0x40_0000), spin_table: 0x100_0010_0000 };
const IO: u64 = 0x2_1000_0000;

fn smc(kind: &str, len: u64) -> N {
    let reg = u64s(&[0x7c60_0000, len, 0x7c50_0000, 0x4000, 0x7c81_0000, 0x100]);
    let props = vec![
        ("compatible", strs(&["iop,ascwrap-v6"])),
        ("device_type", strs(&[kind])),
        ("reg", reg),
    ];
    node("smc", props, vec![])
}

#[test]
fn the_smc_is_handed_to_the_kernel_with_its_asc_window() {
    let blob = adt_with(vec![smc("smc", 0x8_8000)]);
    let adt = Adt::new(&blob).unwrap();
    assert_eq!(find(&adt), Some((IO + 0x7c60_0000, 0x8_8000)));
    let m = machine::read(&adt).unwrap();
    let (mut out, mut strings) = (vec![0u8; 16384], vec![0u8; 1024]);
    let len = kernel_tree::write(&m, &PLAN, &mut out, &mut strings).unwrap();
    let fdt = Fdt::from_bytes(&out[..len]).unwrap();
    let n = fdt.nodes().flatten().find(|n| n.name.starts_with(b"smc@")).expect("written");
    assert!(fdt.property(&n, b"compatible").unwrap().unwrap().compatible_matches(b"apple,smc"));
    assert_eq!(fdt.mmio(&n, 0).unwrap(), Some((IO + 0x7c60_0000, 0x8_8000)));
    assert_eq!(fdt.mmio(&n, 1).unwrap(), None, "the ASC window alone");
    assert_eq!(
        kernel_smc(&fdt),
        Ok(Some((IO + 0x7c60_0000, 0x8_8000))),
        "the kernel's finder reads it back"
    );
}

#[test]
fn another_type_or_too_short_a_window_is_not_written() {
    for s in [smc("aop", 0x8_8000), smc("smc", 0xbfff)] {
        let blob = adt_with(vec![s]);
        assert_eq!(find(&Adt::new(&blob).unwrap()), None);
    }
}
