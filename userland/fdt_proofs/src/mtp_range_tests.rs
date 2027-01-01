// NONOS Operating System (AGPL-3.0-or-later)
//! The device addresses the DART of MTP is meant for: two numbers of 64 bits
//! on the one ASC node, or none.

use crate::arch::fdt::find::mtp::range;
use crate::arch::fdt::Fdt;
use crate::builder::{cells, text, Builder, END};

/// The range read from a tree with an ASC node for each of `given`.
fn read(given: &[&[u32]]) -> Option<(u64, u64)> {
    let mut b = Builder::default().begin("");
    for cell in given {
        b = b.begin("mtp").prop("compatible", &text("apple,rtk-helper-asc4"));
        b = b.prop("nonos,dma-range", &cells(cell)).end();
    }
    range(&Fdt::from_bytes(&b.end().token(END).finish()).unwrap())
}

#[test]
fn a_range_is_two_numbers_of_64_bits_on_the_one_node() {
    let whole: &[u32] = &[0x100, 0x4000, 0, 0xffff_0000];
    assert_eq!(read(&[whole]), Some((0x100_0000_4000, 0xffff_0000)));
    for bad in [&whole[..3], &[0x100, 0x4000, 0, 0], &[u32::MAX, 0, 1, 0], &[], &[1; 5]] {
        assert_eq!(read(&[bad]), None, "{bad:x?}");
    }
    assert_eq!(read(&[whole, whole]), None, "two nodes");
    assert_eq!(read(&[]), None);
}
