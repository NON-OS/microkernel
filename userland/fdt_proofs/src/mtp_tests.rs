// NONOS Operating System (AGPL-3.0-or-later)
//! MTP behind its DART: one stream, the same on both nodes. A second one,
//! on the same DART or another, refuses the pair.

use crate::arch::fdt::find::mtp::find;
use crate::arch::fdt::{Fdt, FdtError};
use crate::builder::{cells, text, Builder, END};

/// DARTs at phandles 1 and 2, and the two nodes with `iommus` each.
fn stream(mailbox: &[u32], hid: &[u32]) -> Result<Option<(u32, u8)>, FdtError> {
    let mut b = Builder::default().begin("");
    b = b.prop("#address-cells", &cells(&[1])).prop("#size-cells", &cells(&[1]));
    for (name, phandle) in [("dart1", 1), ("dart2", 2)] {
        b = b.begin(name).prop("#iommu-cells", &cells(&[1]));
        b = b.prop("phandle", &cells(&[phandle])).end();
    }
    b = b.begin("mailbox@1000").prop("compatible", &text("apple,asc-mailbox-v4"));
    b = b.prop("reg", &cells(&[0x1000, 0x1000])).prop("iommus", &cells(mailbox)).end();
    b = b.begin("input@4000").prop("compatible", &text("apple,dockchannel-hid"));
    b = b.prop("reg", &cells(&[0x4000, 0x100, 0x5000, 0x100]));
    b = b.prop("apple,fifo-size", &cells(&[0x800])).prop("iommus", &cells(hid)).end();
    let blob = b.end().token(END).finish();
    find(&Fdt::from_bytes(&blob).unwrap()).map(|m| m.map(|m| (m.dart, m.stream)))
}

#[test]
fn mtp_has_one_stream_the_same_on_both_nodes() {
    assert_eq!(stream(&[1, 3], &[1, 3]), Ok(Some((1, 3))));
    for (mailbox, hid) in [
        (&[1, 3, 1, 4][..], &[1, 3, 1, 4][..]),
        (&[1, 3, 2, 3], &[1, 3, 2, 3]),
        (&[1, 3], &[2, 3]),
        (&[1, 3], &[1, 4]),
        (&[1, 0x100], &[1, 0x100]),
    ] {
        assert_eq!(stream(mailbox, hid), Err(FdtError::BadCells), "{mailbox:x?} {hid:x?}");
    }
}
