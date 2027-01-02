// NONOS Operating System (AGPL-3.0-or-later)
//! A description of MTP that is refused is told by the part that was wrong,
//! and one that is taken, or is not there, by none.

use std::collections::BTreeSet;

use crate::arch::fdt::find::mtp::{find, refused_at};
use crate::arch::fdt::find::mtp_part::Part;
use crate::arch::fdt::Fdt;
use crate::builder::{cells, text, Builder, END};

#[derive(Clone, Copy)]
struct Tree {
    hids: usize,
    mailbox: u32,
    config: u32,
    data: u32,
    fifo: u32,
    stream: u32,
    asc: u32,
}

const WHOLE: Tree = Tree {
    hids: 1,
    mailbox: 0x4000,
    config: 0x100,
    data: 0x100,
    fifo: 0x800,
    stream: 3,
    asc: 0x88000,
};

fn at(t: Tree) -> Option<Part> {
    let mut b = Builder::default().begin("");
    b = b.prop("#address-cells", &cells(&[1])).prop("#size-cells", &cells(&[1]));
    b = b.begin("dart").prop("#iommu-cells", &cells(&[1])).prop("phandle", &cells(&[1])).end();
    b = b.begin("mtp").prop("compatible", &text("apple,rtk-helper-asc4"));
    b = b.prop("reg", &cells(&[0x10000, t.asc])).prop("iommus", &cells(&[1, 3])).end();
    b = b.begin("mailbox").prop("compatible", &text("apple,asc-mailbox-v4"));
    b = b.prop("reg", &cells(&[0x18000, t.mailbox])).prop("iommus", &cells(&[1, 3])).end();
    for _ in 0..t.hids {
        b = b.begin("input").prop("compatible", &text("apple,dockchannel-hid"));
        b = b.prop("reg", &cells(&[0x40000, t.config, 0x50000, t.data]));
        b = b.prop("apple,fifo-size", &cells(&[t.fifo]));
        b = b.prop("iommus", &cells(&[1, t.stream])).end();
    }
    let blob = b.end().token(END).finish();
    let fdt = Fdt::from_bytes(&blob).unwrap();
    let part = refused_at(&fdt);
    assert_eq!(part.is_some(), find(&fdt).is_err(), "told for what is refused alone");
    part
}

#[test]
fn each_part_that_is_wrong_is_told() {
    assert_eq!(at(WHOLE), None);
    let wrong = [
        (Tree { hids: 0, ..WHOLE }, Part::Nodes),
        (Tree { hids: 2, ..WHOLE }, Part::Nodes),
        (Tree { mailbox: 0x83f, ..WHOLE }, Part::Mailbox),
        (Tree { config: 7, ..WHOLE }, Part::Config),
        (Tree { data: 0x2f, ..WHOLE }, Part::Data),
        (Tree { fifo: 0, ..WHOLE }, Part::Fifo),
        (Tree { stream: 4, ..WHOLE }, Part::Stream),
        (Tree { asc: 0x8000, ..WHOLE }, Part::Asc),
    ];
    for (tree, part) in wrong {
        assert_eq!(at(tree), Some(part));
    }
    let words: BTreeSet<_> = wrong.iter().map(|(_, part)| part.words()).collect();
    assert_eq!(words.len(), 7, "each in words of its own");
}
