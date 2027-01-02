// NONOS Operating System (AGPL-3.0-or-later)
//! The SRAM of MTP: the second window of its one ASC node, by its name.

use crate::arch::fdt::find::mtp_sram::sram;
use crate::arch::fdt::Fdt;
use crate::builder::{cells, text, Builder, END};

/// Read from `nodes` ASC nodes with these windows, 32 bits each.
fn read(nodes: usize, names: &[u8], reg: &[u32]) -> Option<(u64, u64)> {
    let mut b = Builder::default().begin("");
    b = b.prop("#address-cells", &cells(&[1])).prop("#size-cells", &cells(&[1]));
    for _ in 0..nodes {
        b = b.begin("mtp").prop("compatible", &text("apple,rtk-helper-asc4"));
        b = b.prop("reg-names", names).prop("reg", &cells(reg)).end();
    }
    sram(&Fdt::from_bytes(&b.end().token(END).finish()).unwrap())
}

const NAMES: &[u8] = b"asc\0sram\0";

#[test]
fn it_is_the_second_window_when_it_is_named() {
    let reg = [0x8000, 0x4000, 0xc000, 0x1000];
    assert_eq!(read(1, NAMES, &reg), Some((0xc000, 0x1000)));
    assert_eq!(read(1, NAMES, &[0x8000, 0x4000, 0x7000, 0x1000]), Some((0x7000, 0x1000)));
    assert_eq!(read(1, b"asc\0", &reg), None, "not named");
    assert_eq!(read(1, b"asc\0logs\0", &reg), None, "another window");
    assert_eq!(read(1, NAMES, &reg[..2]), None, "named and not given");
    assert_eq!((read(0, NAMES, &reg), read(2, NAMES, &reg)), (None, None));
}

#[test]
fn one_that_is_empty_or_reaches_into_the_asc_is_none() {
    for (base, len) in [(0xc000, 0), (0xbfff, 0x10), (0x7000, 0x1001), (0x8000, 0x4000)] {
        assert_eq!(read(1, NAMES, &[0x8000, 0x4000, base, len]), None, "{base:x}");
    }
}
