// NONOS Operating System (AGPL-3.0-or-later)
//! The boot arguments iBoot passes in x0, laid out here as XNU's boot_args
//! is: the ADT's virtual address carried to its physical one, each known
//! revision's command line length, and refusal of a short buffer, an
//! unknown revision and a device tree that does not lie inside the RAM the
//! arguments describe.

use crate::boot_args::*;

const VIRT: u64 = 0xffff_fe00_0700_4000;
const PHYS: u64 = 0x100_0000_4000;
const MEM: u64 = 24 << 30;

fn raw(revision: u16, devtree_virt: u64, devtree_size: u32) -> Vec<u8> {
    let mut b = vec![0u8; HEADER_LEN + 1024 + 16];
    b[0..2].copy_from_slice(&revision.to_le_bytes());
    b[2..4].copy_from_slice(&2u16.to_le_bytes());
    for (at, v) in [(8, VIRT), (16, PHYS), (24, MEM), (32, PHYS + 0x80_0000)] {
        b[at..at + 8].copy_from_slice(&v.to_le_bytes());
    }
    for (i, v) in [0x3_0000_0000u64, 0x3_0000_0000, 2560 * 4, 2560, 1664, 30].iter().enumerate() {
        b[40 + 8 * i..48 + 8 * i].copy_from_slice(&v.to_le_bytes());
    }
    b[88..92].copy_from_slice(&0x8142u32.to_le_bytes());
    b[96..104].copy_from_slice(&devtree_virt.to_le_bytes());
    b[104..108].copy_from_slice(&devtree_size.to_le_bytes());
    b
}

#[test]
fn the_tree_is_found_at_its_physical_address() {
    let a = parse(&raw(2, VIRT + 0x60_0000, 0x7_3000)).unwrap();
    assert_eq!(a.devtree, PHYS + 0x60_0000);
    assert_eq!(a.devtree_size, 0x7_3000);
    assert_eq!((a.virt_base, a.phys_base, a.mem_size), (VIRT, PHYS, MEM));
    assert_eq!(a.top_of_kernel_data, PHYS + 0x80_0000);
    assert_eq!((a.video.width, a.video.height, a.video.depth), (2560, 1664, 30));
}

#[test]
fn each_known_revision_has_its_command_line() {
    for (rev, len) in [(1, 256), (2, 608), (3, 1024)] {
        assert_eq!(parse(&raw(rev, VIRT + 0x1000, 16)).unwrap().cmdline_len, len);
    }
    assert_eq!(parse(&raw(0, VIRT + 0x1000, 16)), Err(BootArgsError::UnknownRevision(0)));
    assert_eq!(parse(&raw(4, VIRT + 0x1000, 16)), Err(BootArgsError::UnknownRevision(4)));
}

#[test]
fn every_short_buffer_is_refused() {
    let b = raw(2, VIRT + 0x1000, 16);
    for len in 0..HEADER_LEN {
        assert_eq!(parse(&b[..len]), Err(BootArgsError::Short), "{len}");
    }
    assert!(parse(&b[..HEADER_LEN]).is_ok());
}

#[test]
fn a_tree_outside_ram_is_refused() {
    // Below the mapping's virtual base: the subtraction would wrap.
    assert_eq!(parse(&raw(2, VIRT - 1, 16)), Err(BootArgsError::DevtreeOutside));
    // Its last byte one past the RAM described.
    let end = VIRT + MEM;
    assert_eq!(parse(&raw(2, end - 16, 17)), Err(BootArgsError::DevtreeOutside));
    assert!(parse(&raw(2, end - 16, 16)).is_ok(), "ending exactly at the end of RAM");
    // Empty, or so far up the addition overflows.
    assert_eq!(parse(&raw(2, VIRT + 0x1000, 0)), Err(BootArgsError::DevtreeOutside));
    assert_eq!(parse(&raw(2, u64::MAX, 16)), Err(BootArgsError::DevtreeOutside));
}

#[test]
fn a_top_of_loaded_data_outside_ram_is_refused() {
    let with_top = |top: u64| {
        let mut b = raw(2, VIRT + 0x1000, 16);
        b[32..40].copy_from_slice(&top.to_le_bytes());
        parse(&b).map(|a| a.top_of_kernel_data)
    };
    // Every header behind the stage is read below this address.
    for top in [0, PHYS - 1, PHYS + MEM + 1, u64::MAX] {
        assert_eq!(with_top(top), Err(BootArgsError::TopOutside), "{top:#x}");
    }
    for top in [PHYS, PHYS + 0x80_0000, PHYS + MEM] {
        assert_eq!(with_top(top), Ok(top));
    }
}
