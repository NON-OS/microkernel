// NONOS Operating System (AGPL-3.0-or-later)
//! The Apple DART finder: every `apple,t8110-dart` node with a window
//! through its parents' `ranges`, a phandle and one `#iommu-cells`, in tree
//! order; and a tree that describes any one of them wrongly describes none.

use crate::arch::fdt::find::dart::{find, named, DartInfo, MAX_DARTS};
use crate::arch::fdt::{Fdt, FdtError};
use crate::builder::{cells, text, Builder, END};

/// The properties of a DART node, any of which a case may leave out or change.
#[derive(Clone, Copy)]
struct Node {
    reg: Option<[u32; 2]>,
    phandle: Option<u32>,
    cells: Option<u32>,
}

const GOOD: Node = Node { reg: Some([0x1000_0000, 0x4000]), phandle: Some(7), cells: Some(1) };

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
    let second = Node { reg: Some([0x1000_8000, 0x8000]), phandle: Some(9), ..GOOD };
    let got = found(&[GOOD, second]).unwrap();
    let want = [
        DartInfo { base: 0x2_1000_0000, size: 0x4000, phandle: 7 },
        DartInfo { base: 0x2_1000_8000, size: 0x8000, phandle: 9 },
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

/// Two DARTs, phandles 7 and 9, and a device with each `iommus`.
fn with_devices(iommus: &[&[u32]]) -> Vec<u8> {
    let mut b = Builder::default().begin("");
    b = b.prop("#address-cells", &cells(&[2])).prop("#size-cells", &cells(&[2]));
    for (at, phandle) in [(0x1000_0000, 7), (0x2000_0000, 9)] {
        b = b.begin("dart").prop("compatible", &text("apple,t8110-dart"));
        b = b.prop("reg", &cells(&[0, at, 0, 0x4000])).prop("phandle", &cells(&[phandle]));
        b = b.prop("#iommu-cells", &cells(&[1])).end();
    }
    for i in iommus {
        b = b.begin("device").prop("iommus", &cells(i)).end();
    }
    b.end().token(END).finish()
}

#[test]
fn only_the_darts_a_device_names_are_kept_and_all_when_none_is() {
    let kept = |iommus: &[&[u32]]| {
        let blob = with_devices(iommus);
        let fdt = Fdt::from_bytes(&blob).unwrap();
        let darts = named(&fdt, &find(&fdt).unwrap())?;
        Ok::<_, FdtError>(darts.iter().map(|d| d.phandle).collect::<Vec<_>>())
    };
    assert_eq!(kept(&[&[9, 0]]), Ok(vec![9]));
    assert_eq!(kept(&[&[9, 7]]), Ok(vec![9]), "a stream numbered 7 names no DART");
    assert_eq!(kept(&[&[9, 0, 7, 1]]), Ok(vec![7, 9]));
    assert_eq!(kept(&[&[9, 0], &[7, 1]]), Ok(vec![7, 9]));
    assert_eq!(kept(&[]), Ok(vec![7, 9]));
    assert_eq!(kept(&[&[5, 0]]), Ok(vec![7, 9]));
}
