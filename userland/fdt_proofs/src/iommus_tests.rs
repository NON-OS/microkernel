// NONOS Operating System (AGPL-3.0-or-later)
//! A device's `iommus`: its streams, each with its unit, when every entry is one
//! cell; what the kernel cannot honour is `Unreadable`, never cut
//! short; and a platform device carries what its node says.

use crate::arch::fdt::find::iommus::{iommus, Iommus};
use crate::arch::fdt::find::platform::{find, PlatformDevice};
use crate::arch::fdt::{Fdt, FdtError};
use crate::builder::{cells, text, Builder, END};

/// Units at phandles 1 and 3 (one cell) and 2 (two cells), and a device.
fn tree(prop: Option<&[u32]>) -> Vec<u8> {
    let mut b = Builder::default().begin("");
    b = b.prop("#address-cells", &cells(&[1])).prop("#size-cells", &cells(&[1]));
    b = b.begin("smmu").prop("#iommu-cells", &cells(&[1])).prop("phandle", &cells(&[1])).end();
    b = b.begin("other").prop("#iommu-cells", &cells(&[2])).prop("phandle", &cells(&[2])).end();
    b = b.begin("third").prop("#iommu-cells", &cells(&[1])).prop("phandle", &cells(&[3])).end();
    b = b
        .begin("dev@1000")
        .prop("compatible", &text("generic-xhci"))
        .prop("reg", &cells(&[0x1000, 0x100]));
    if let Some(prop) = prop {
        b = b.prop("iommus", &cells(prop));
    }
    b.end().end().token(END).finish()
}

fn read(prop: Option<&[u32]>) -> Result<Iommus, FdtError> {
    let blob = tree(prop);
    let fdt = Fdt::from_bytes(&blob).unwrap();
    let node = fdt.find_path(b"/dev@1000").unwrap().unwrap();
    iommus(&fdt, &node)
}

/// `entries` as read: the rest of the list is zeros.
fn streams(entries: &[(u32, u32)]) -> Iommus {
    let mut all = [(0, 0); 4];
    all[..entries.len()].copy_from_slice(entries);
    Iommus::Streams { entries: all, count: entries.len() as u8 }
}

#[test]
fn every_stream_is_read_with_its_unit() {
    assert_eq!(read(None), Ok(Iommus::None));
    assert_eq!(read(Some(&[1, 0x10, 1, 0x11])), Ok(streams(&[(1, 0x10), (1, 0x11)])));
    assert_eq!(
        read(Some(&[1, 1, 1, 2, 1, 3, 1, 4])),
        Ok(streams(&[(1, 1), (1, 2), (1, 3), (1, 4)]))
    );
    // One stream id on two units is two streams.
    assert_eq!(read(Some(&[3, 0, 1, 0])), Ok(streams(&[(3, 0), (1, 0)])));
}

#[test]
fn what_cannot_be_honoured_is_unreadable() {
    let one_cell: &[u8] = b"iommus entries that are not one cell each";
    assert_eq!(read(Some(&[])), Ok(Iommus::Unreadable(one_cell)));
    assert_eq!(read(Some(&[1, 0x10, 1])), Ok(Iommus::Unreadable(one_cell)));
    assert_eq!(read(Some(&[2, 0x10])), Ok(Iommus::Unreadable(one_cell)));
    assert_eq!(read(Some(&[1, 0x10, 2, 0x10])), Ok(Iommus::Unreadable(one_cell)));
    let twice = Ok(Iommus::Unreadable(b"iommus naming one stream twice"));
    assert_eq!(read(Some(&[1, 0x10, 1, 0x10])), twice);
    assert_eq!(read(Some(&[1, 0x10, 3, 0x10, 1, 0x10])), twice);
    let mixed = read(Some(&[1, 0x10, 1, 0x11, 1, 0x12, 1, 0x13, 1, 0x14]));
    assert_eq!(mixed, Ok(Iommus::Unreadable(b"more stream ids than kept")));
    assert_eq!(read(Some(&[9, 0x10])), Err(FdtError::NoSuchNode));
}

#[test]
fn a_platform_device_carries_its_iommus() {
    for (prop, want) in [
        (None, Iommus::None),
        (Some(&[1u32, 0x20][..]), streams(&[(1, 0x20)])),
        (Some(&[1, 0x20, 3, 0x21][..]), streams(&[(1, 0x20), (3, 0x21)])),
    ] {
        let blob = tree(prop);
        let mut out = [PlatformDevice::EMPTY; 2];
        assert_eq!(find(&Fdt::from_bytes(&blob).unwrap(), &mut out), Ok(1));
        assert_eq!(out[0].iommus, want);
    }
}
