// NONOS Operating System (AGPL-3.0-or-later)
//! The ASC window of MTP: taken only when it holds the mailbox where every
//! ASC has it and sits behind the same stream. A tree of an older stage has
//! none and still describes MTP.

use crate::arch::fdt::find::mtp::find;
use crate::arch::fdt::{Fdt, FdtError};
use crate::builder::{cells, text, Builder, END};

/// MTP as its stage writes it, and an ASC node for each of `ascs`: base,
/// size and stream.
fn asc(ascs: &[[u32; 3]], mtp: bool) -> Result<Option<Option<(u64, u64)>>, FdtError> {
    let mut b = Builder::default().begin("");
    b = b.prop("#address-cells", &cells(&[1])).prop("#size-cells", &cells(&[1]));
    b = b.begin("dart").prop("#iommu-cells", &cells(&[1])).prop("phandle", &cells(&[1])).end();
    for &[base, size, stream] in ascs {
        b = b.begin("mtp").prop("compatible", &text("apple,rtk-helper-asc4"));
        b = b.prop("reg", &cells(&[base, size])).prop("iommus", &cells(&[1, stream])).end();
    }
    if mtp {
        b = b.begin("mailbox").prop("compatible", &text("apple,asc-mailbox-v4"));
        b = b.prop("reg", &cells(&[0x18000, 0x4000])).prop("iommus", &cells(&[1, 3])).end();
        b = b.begin("input").prop("compatible", &text("apple,dockchannel-hid"));
        b = b.prop("reg", &cells(&[0x40000, 0x100, 0x50000, 0x100]));
        b = b.prop("apple,fifo-size", &cells(&[0x800])).prop("iommus", &cells(&[1, 3])).end();
    }
    let blob = b.end().token(END).finish();
    find(&Fdt::from_bytes(&blob).unwrap()).map(|m| m.map(|m| m.asc))
}

#[test]
fn the_asc_window_is_read_and_one_from_an_older_stage_is_none() {
    assert_eq!(asc(&[[0x10000, 0x88000, 3]], true), Ok(Some(Some((0x10000, 0x88000)))));
    assert_eq!(asc(&[], true), Ok(Some(None)));
    assert_eq!(asc(&[], false), Ok(None));
}

#[test]
fn a_window_not_around_this_mailbox_is_refused() {
    for (ascs, mtp) in [
        (&[[0x14000, 0x88000, 3]][..], true),
        (&[[0x10000, 0x8000, 3]], true),
        (&[[0x10000, 0x883f, 3]], true),
        (&[[0x10000, 0x88000, 4]], true),
        (&[[0x10000, 0x88000, 3], [0x10000, 0x88000, 3]], true),
        (&[[0x10000, 0x88000, 3]], false),
    ] {
        assert_eq!(asc(ascs, mtp), Err(FdtError::BadCells), "{ascs:x?} {mtp}");
    }
}
