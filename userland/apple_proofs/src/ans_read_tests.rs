// NONOS Operating System (AGPL-3.0-or-later)
//! What may be asked of the SSD: the Identify page of namespace 1 and the
//! buffers of reads, each shape the driver cannot serve refused by its name,
//! and a read let through only when each of its blocks is in the namespace,
//! tried on every small namespace and at the edge of 64 bits.

use crate::apple::ans_command::Buffer;
use crate::apple::ans_namespace::{BadNamespace, Namespace};
use crate::apple::ans_read::Beyond;

pub const PAGE: u64 = 0x9000_0000;

pub fn namespace(blocks: u64) -> Namespace {
    let mut page = [0; 192];
    page[..8].copy_from_slice(&blocks.to_le_bytes());
    page[128 + 2] = 12;
    Namespace::parse(&page).unwrap()
}

/// A buffer at a plain number: the model has no memory of the host.
pub fn at(pa: u64, len: u64) -> Option<Buffer> {
    // SAFETY: no device of the host sees the address; the model machine keeps
    // the bytes written there in a map of its own.
    unsafe { Buffer::new(pa, len) }
}

pub fn buffer(blocks: u64) -> Buffer {
    at(PAGE, 4096 * blocks).unwrap()
}

#[test]
fn a_namespace_or_buffer_of_the_wrong_shape_is_refused() {
    let bad = |at: usize, v: u8| {
        let mut p = [0; 192];
        (p[0], p[130]) = (1, 12);
        p[at] = v;
        Namespace::parse(&p).err()
    };
    assert_eq!(bad(30, 0), None);
    assert_eq!(bad(0, 0), Some(BadNamespace::Empty));
    assert_eq!(bad(26, 1), Some(BadNamespace::Format));
    assert_eq!(bad(26, 0x20), Some(BadNamespace::Format));
    assert_eq!(bad(128, 1), Some(BadNamespace::Metadata));
    assert_eq!(bad(129, 1), Some(BadNamespace::Metadata));
    for shift in [0, 9, 11, 13, 14, 64, 255] {
        assert_eq!(bad(130, shift), Some(BadNamespace::BlockSize), "{shift}");
    }
    assert_eq!(bad(7, 0x80), Some(BadNamespace::TooLarge));
    for len in [0, 1, 512, 4095, 4097, 12288, u64::MAX] {
        assert_eq!(at(PAGE, len), None, "{len}");
    }
    for pa in [0, 1, 0x1200, !0xfff] {
        assert_eq!(at(pa, 4096), None, "{pa:#x}");
    }
    assert!(at(!0x1fff, 4096).is_some());
}

#[test]
fn the_format_in_use_is_the_one_read() {
    let mut p = [0; 192];
    (p[0], p[25], p[26]) = (9, 3, 3);
    p[128 + 4 * 3 + 2] = 12;
    assert_eq!(Namespace::parse(&p).unwrap().blocks(), 9);
    p[26] = 2;
    assert_eq!(Namespace::parse(&p), Err(BadNamespace::BlockSize));
}

#[test]
fn a_read_goes_out_only_wholly_inside_the_namespace() {
    for n in 1..6 {
        let ns = namespace(n);
        for (lba, blocks) in (0..n + 3).flat_map(|a| [(a, 1), (a, 2)]) {
            let walk = (lba..lba + blocks).all(|b| b < n);
            assert_eq!(ns.read(lba, buffer(blocks)).is_ok(), walk, "{blocks} from {lba} of {n}");
        }
        for lba in [u64::MAX, u64::MAX - 1, 1 << 32, 1 << 52] {
            assert_eq!(ns.read(lba, buffer(2)), Err((Beyond, buffer(2))), "its buffer back");
        }
    }
    let large = namespace(1 << 51);
    let r = large.read((1 << 51) - 1, buffer(1)).unwrap();
    assert_eq!((large.admits(&r), namespace(1000).admits(&r)), (Ok(()), Err(Beyond)));
}
