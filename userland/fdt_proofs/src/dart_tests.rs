// NONOS Operating System (AGPL-3.0-or-later)
//! The Apple DART finder: every `apple,t8110-dart` node with a window
//! through its parents' `ranges`, a phandle and one `#iommu-cells`, in tree
//! order; and a tree that describes any one of them wrongly describes none.

use crate::arch::fdt::find::dart::{find, DartInfo, MAX_DARTS};
use crate::arch::fdt::{Fdt, FdtError};
use crate::builder::{cells, text, Builder, END};

/// The properties of a DART node, any of which a case may leave out or change.
#[derive(Clone, Copy)]
struct Node {
    reg: Option<[u32; 2]>,
    phandle: Option<u32>,
    cells: Option<u32>,
    coherent: bool,
}

const GOOD: Node =
    Node { reg: Some([0x1000_0000, 0x4000]), phandle: Some(7), cells: Some(1), coherent: true };

/// A root of one address and one size cell, a bus at 0x2_0000_0000 whose
/// `ranges` maps its 0 there, and `nodes` under the bus.
fn tree(nodes: &[Node]) -> Vec<u8> {
    let mut b = Builder::default().begin("");
    b = b.prop("#address-cells", &cells(&[2])).prop("#size-cells", &cells(&[2]));
    b = b.begin("arm-io").prop("compatible", &text("simple-bus"));
    b = b.prop("#address-cells", &cells(&[1])).prop("#size-cells", &cells(&[1]));
    b = b.prop("ranges", &cells(&[0, 0x2, 0, 0x4000_0000]));
    for n in nodes {
        b = b.begin("dart").prop("compatible", &text("apple,t8110-dart"));
        if let Some(r) = n.reg {
            b = b.prop("reg", &cells(&r));
        }
        if let Some(p) = n.phandle {
            b = b.prop("phandle", &cells(&[p]));
        }
        if let Some(c) = n.cells {
            b = b.prop("#iommu-cells", &cells(&[c]));
        }
        if n.coherent {
            b = b.prop("dma-coherent", &[]);
        }
        b = b.end();
    }
    b.end().end().token(END).finish()
}

fn found(nodes: &[Node]) -> Result<Vec<DartInfo>, FdtError> {
    let blob = tree(nodes);
    find(&Fdt::from_bytes(&blob).unwrap()).map(|d| d.iter().copied().collect())
}

#[test]
fn each_dart_is_found_in_tree_order_through_its_parents_ranges() {
    let second =
        Node { reg: Some([0x1000_8000, 0x8000]), phandle: Some(9), coherent: false, ..GOOD };
    let got = found(&[GOOD, second]).unwrap();
    let want = [
        DartInfo { base: 0x2_1000_0000, size: 0x4000, phandle: 7, coherent: true },
        DartInfo { base: 0x2_1000_8000, size: 0x8000, phandle: 9, coherent: false },
    ];
    assert_eq!(got, want);
    let blob = tree(&[GOOD, second]);
    let darts = find(&Fdt::from_bytes(&blob).unwrap()).unwrap();
    assert_eq!(darts.by_phandle(9).map(|d| d.base), Some(0x2_1000_8000));
    assert_eq!(darts.by_phandle(8), None);
    assert_eq!(found(&[]), Ok(vec![]));
}

#[test]
fn a_dart_described_wrongly_refuses_every_dart() {
    // Each beside a good DART, with a phandle of its own unless the case is the phandle.
    let other = Node { phandle: Some(8), ..GOOD };
    let cases = [
        Node { reg: None, ..other },
        Node { reg: Some([0x1000_0000, 0x17ff]), ..other },
        Node { phandle: None, ..other },
        Node { phandle: Some(0), ..other },
        Node { cells: None, ..other },
        Node { cells: Some(2), ..other },
    ];
    for bad in cases {
        assert_eq!(found(&[GOOD, bad]).err(), Some(FdtError::BadCells));
    }
    let twice = Node { reg: Some([0x1000_8000, 0x4000]), ..GOOD };
    assert_eq!(found(&[GOOD, twice]).err(), Some(FdtError::BadCells), "a phandle given twice");
}

#[test]
fn more_darts_than_kept_refuses_them_all() {
    let many: Vec<Node> = (0..=MAX_DARTS as u32)
        .map(|i| Node {
            reg: Some([0x1000_0000 + i * 0x4000, 0x4000]),
            phandle: Some(i + 1),
            ..GOOD
        })
        .collect();
    assert_eq!(found(&many[..MAX_DARTS]).map(|d| d.len()), Ok(MAX_DARTS));
    assert_eq!(found(&many).err(), Some(FdtError::BadCells));
}
