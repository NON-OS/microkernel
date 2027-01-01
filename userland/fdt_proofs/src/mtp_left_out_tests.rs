// NONOS Operating System (AGPL-3.0-or-later)
//! That MTP was left out is told whatever the reason reads as; a tree without
//! the node tells nothing.

use crate::arch::fdt::find::mtp_left_out::{find, LeftOut};
use crate::arch::fdt::Fdt;
use crate::builder::{cells, text, Builder, END};

fn read(why: Option<&[u32]>) -> Option<LeftOut> {
    let mut b = Builder::default().begin("").begin("mtp-left-out");
    b = b.prop("compatible", &text("nonos,mtp-left-out"));
    if let Some(why) = why {
        b = b.prop("nonos,why", &cells(why));
    }
    find(&Fdt::from_bytes(&b.end().end().token(END).finish()).unwrap())
}

#[test]
fn it_is_told_with_any_reason_or_none() {
    assert_eq!(read(Some(&[2])), Some(LeftOut::NoDart));
    for why in [None, Some(&[1][..]), Some(&[3]), Some(&[])] {
        assert_eq!(read(why), Some(LeftOut::Unread), "{why:?}");
    }
    let bare = Builder::default().begin("").end().token(END).finish();
    assert_eq!(find(&Fdt::from_bytes(&bare).unwrap()), None);
}
