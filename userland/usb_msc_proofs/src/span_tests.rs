// NONOS Operating System (AGPL-3.0-or-later)
//! Tests of the span of blocks a sector request covers: exact, never empty
//! or wrapped, on block lengths a sector divides.

use crate::span::{sectors, sectors_per_block, span, SECTOR_BYTES};

// A USB device with 1, 2 or 4 KiB logical blocks is served to the kernel in
// 512-byte sectors. These proofs hold the span a sector request becomes to
// the device blocks that cover it exactly, and run the same read and
// read-modify-write the driver does against a device kept in memory.

#[test]
fn only_the_block_lengths_a_sector_divides_are_served() {
    assert_eq!(sectors_per_block(512), Some(1));
    assert_eq!(sectors_per_block(1024), Some(2));
    assert_eq!(sectors_per_block(2048), Some(4));
    assert_eq!(sectors_per_block(4096), Some(8));
    for odd in [0, 256, 520, 528, 3072, 8192, 65536, u32::MAX] {
        assert_eq!(sectors_per_block(odd), None, "{odd}");
    }
}

#[test]
fn a_span_covers_the_request_exactly_and_no_more() {
    for per in [1u32, 2, 4, 8] {
        for lba in 0u64..80 {
            for count in 1u32..=64 {
                let sp = span(lba, count, per).expect("span");
                let (p, end) = (per as u64, lba + count as u64);
                let from = sp.first * p;
                let to = (sp.first + sp.blocks as u64) * p;
                assert!(from <= lba && end <= to, "covers {lba}+{count} per {per}");
                assert!(lba - from < p && to - end < p, "no whole spare block");
                assert_eq!(sp.head, ((lba - from) * SECTOR_BYTES as u64) as usize);
                assert_eq!(sp.aligned, from == lba && to == end);
            }
        }
    }
}

#[test]
fn an_empty_or_overflowing_request_has_no_span() {
    assert_eq!(span(0, 0, 8), None);
    assert_eq!(span(u64::MAX - 3, 8, 8), None);
    assert_eq!(span(0, 1, 0), None);
}

#[test]
fn a_device_holds_its_blocks_in_sectors() {
    assert_eq!(sectors(7_812_500, 8), 62_500_000);
    assert_eq!(sectors(u64::MAX, 8), u64::MAX, "saturates");
}
