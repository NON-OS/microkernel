// NONOS Operating System (AGPL-3.0-or-later)
//! Named cases of the copy paths: ranges that wrap or reach into the kernel
//! half, tables that withhold user access, 2 MiB blocks, device windows, and
//! the typed and heap readers.

use crate::arch::paging::descriptor::flags;
use crate::check::{expected, Page, MOST, USER_END};
use crate::model::{bytes, entry, put, read, Space, BLOCK, KERNEL_RW, PAGE, USER_RO, USER_RW};
use crate::usercopy::{
    copy_from_user, copy_to_user, read_user_bytes, read_user_value, write_user_bytes,
    write_user_value, UsercopyError,
};

#[test]
fn a_range_that_wraps_is_refused_before_any_byte() {
    let _space = Space::fresh();
    let mut dst = [7u8; 64];
    assert_eq!(copy_from_user(u64::MAX - 10, &mut dst), Err(UsercopyError::AddressOverflow));
    assert_eq!(copy_to_user(u64::MAX - 10, &dst), Err(UsercopyError::AddressOverflow));
    assert_eq!(copy_from_user(u64::MAX, &mut dst[..2]), Err(UsercopyError::AddressOverflow));
    assert_eq!(dst, [7u8; 64]);
}

#[test]
fn a_range_into_the_kernel_half_is_refused_with_its_user_part_mapped() {
    let space = Space::fresh();
    let last = (USER_END + 1) - PAGE;
    let frame = space.map(last, PAGE, USER_RW, true);
    bytes(frame, PAGE).fill(3);
    let mut dst = [9u8; 16];
    // The last byte of user space is the end of the last page.
    assert_eq!(copy_from_user(USER_END - 7, &mut dst[..8]), Ok(()));
    assert_eq!(dst[..8], [3u8; 8]);
    assert_eq!(copy_from_user(USER_END - 7, &mut dst), Err(UsercopyError::InvalidAddress));
    // One byte past the top is the first byte of the kernel half.
    assert_eq!(copy_from_user(USER_END - 7, &mut dst[..9]), Err(UsercopyError::InvalidAddress));
    assert_eq!(copy_to_user(USER_END, &dst[..2]), Err(UsercopyError::InvalidAddress));
    assert_eq!(dst[8..], [9u8; 8]);
    assert_eq!(copy_to_user(USER_END - 7, &[1u8; 16]), Err(UsercopyError::InvalidAddress));
    assert!(bytes(frame, PAGE).iter().all(|&b| b == 3), "a refused write moved a byte");
    for kernel in [USER_END + 1, 0xFFFF_8000_0000_0000, 0xFFFF_FFFF_8000_0000] {
        assert_eq!(copy_from_user(kernel, &mut dst), Err(UsercopyError::InvalidAddress));
        assert_eq!(copy_to_user(kernel, &dst), Err(UsercopyError::InvalidAddress));
    }
}

#[test]
fn a_gap_in_the_middle_refuses_the_whole_copy() {
    let space = Space::fresh();
    let base = 0x40_0000;
    let a = space.map(base, PAGE, USER_RW, true);
    let c = space.map(base + 2 * PAGE, PAGE, USER_RW, true);
    let src = vec![5u8; 3 * PAGE as usize];
    assert_eq!(copy_to_user(base, &src), Err(UsercopyError::PageNotMapped));
    assert!(bytes(a, PAGE).iter().chain(bytes(c, PAGE).iter()).all(|&b| b == 0));
    let mut dst = vec![1u8; src.len()];
    assert_eq!(copy_from_user(base, &mut dst), Err(UsercopyError::PageNotMapped));
    assert!(dst.iter().all(|&b| b == 1), "a refused read wrote the caller's buffer");
    assert_eq!(read_user_bytes(base, src.len()), Err(UsercopyError::PageNotMapped));
}

#[test]
fn a_table_that_withholds_user_access_refuses_every_page_under_it() {
    for level in 2..=4 {
        let space = Space::fresh();
        let va = 0x40_0000;
        space.map(va, PAGE, USER_RW, true);
        let at = entry(va, level);
        put(at, read(at) & !flags::USER);
        let mut dst = [0u8; 4];
        assert_eq!(copy_from_user(va, &mut dst), Err(UsercopyError::PageNotUser), "level {level}");
        assert_eq!(copy_to_user(va, &dst), Err(UsercopyError::PageNotUser), "level {level}");
    }
}

#[test]
fn each_leaf_answers_by_its_own_bits() {
    let space = Space::fresh();
    let base = 0x40_0000;
    space.map(base, PAGE, USER_RO, true);
    space.map(base + PAGE, PAGE, KERNEL_RW, true);
    space.map(base + 2 * PAGE, PAGE, USER_RW, false);
    let mut b = [0u8; 1];
    assert_eq!(copy_from_user(base, &mut b), Ok(()));
    assert_eq!(copy_to_user(base, &b), Err(UsercopyError::PageNotWritable));
    assert_eq!(copy_from_user(base + PAGE, &mut b), Err(UsercopyError::PageNotUser));
    assert_eq!(copy_from_user(base + 2 * PAGE, &mut b), Err(UsercopyError::NotMemory));
    assert_eq!(copy_to_user(base + 2 * PAGE, &b), Err(UsercopyError::NotMemory));
}

#[test]
fn a_block_is_copied_at_any_offset_and_into_the_page_after_it() {
    let space = Space::fresh();
    let va = 0x4000_0000;
    let block = space.map(va, BLOCK, USER_RW, true);
    let next = space.map(va + BLOCK, PAGE, USER_RW, true);
    let src: Vec<u8> = (0..300u32).map(|i| i as u8).collect();
    let at = va + BLOCK - 100;
    assert_eq!(copy_to_user(at, &src), Ok(()));
    assert_eq!(&bytes(block, BLOCK)[(BLOCK - 100) as usize..], &src[..100]);
    assert_eq!(&bytes(next, PAGE)[..200], &src[100..]);
    let mut back = vec![0u8; 300];
    assert_eq!(copy_from_user(at, &mut back), Ok(()));
    assert_eq!(back, src);
    let device = space.map(0x8000_0000, BLOCK, USER_RW, false);
    assert!(device != 0);
    assert_eq!(copy_from_user(0x8000_0000 + 5, &mut back), Err(UsercopyError::NotMemory));
}

#[test]
fn the_typed_readers_take_whole_values_or_none() {
    let space = Space::fresh();
    let base = 0x40_0000;
    let frame = space.map(base, PAGE, USER_RW, true);
    assert_eq!(write_user_value(base + 8, &0x1122_3344_5566_7788u64), Ok(()));
    assert_eq!(read_user_value::<u64>(base + 8), Ok(0x1122_3344_5566_7788));
    assert_eq!(read_user_value::<u64>(base + 9), Err(UsercopyError::MisalignedAddress));
    assert_eq!(write_user_value(base + 4, &1u64), Err(UsercopyError::MisalignedAddress));
    // Eight bytes over the end of the page, the next one absent.
    assert_eq!(read_user_value::<[u8; 8]>(base + PAGE - 4), Err(UsercopyError::PageNotMapped));
    assert_eq!(write_user_value(base + PAGE - 4, &[1u8; 8]), Err(UsercopyError::PageNotMapped));
    assert!(bytes(frame, PAGE)[(PAGE - 4) as usize..].iter().all(|&b| b == 0));
    assert_eq!(write_user_bytes(base, &[6u8; 3]), Ok(()));
    assert_eq!(read_user_bytes(base, 3).as_deref(), Ok(&[6u8; 3][..]));
    assert_eq!(read_user_bytes(base, 16 * 1024 * 1024 + 1), Err(UsercopyError::SizeTooLarge));
}

#[test]
fn a_heap_copy_is_taken_at_none_and_at_its_cap_and_refused_past_it() {
    let space = Space::fresh();
    let base = 0x4000_0000;
    let most = 16 * 1024 * 1024;
    for i in 0..(most as u64 / BLOCK) {
        bytes(space.map(base + i * BLOCK, BLOCK, USER_RW, true), BLOCK).fill(i as u8 + 1);
    }
    assert_eq!(read_user_bytes(base, 0), Ok(Vec::new()));
    let all = read_user_bytes(base, most).expect("16 MiB mapped");
    assert_eq!(all.len(), most);
    assert!(all
        .chunks(BLOCK as usize)
        .enumerate()
        .all(|(i, c)| c.iter().all(|&b| b == i as u8 + 1)));
    assert_eq!(read_user_bytes(base, most + 1), Err(UsercopyError::SizeTooLarge));
}

#[test]
fn the_oracle_refuses_what_the_policy_refuses() {
    let all = |_| Page::Write;
    assert_eq!(expected(all, 0, 1, false), Err(UsercopyError::NullPointer));
    assert_eq!(expected(all, 1, MOST + 1, false), Err(UsercopyError::SizeTooLarge));
    assert_eq!(expected(all, u64::MAX, 2, false), Err(UsercopyError::AddressOverflow));
    assert_eq!(expected(all, USER_END, 2, false), Err(UsercopyError::InvalidAddress));
    assert_eq!(expected(all, USER_END, 1, true), Ok(()));
}

#[test]
fn the_bounds_here_are_those_of_the_kernel() {
    let policy = include_str!("../../../../src/usercopy/policy.rs");
    assert!(policy.contains("USER_SPACE_END: u64 = 0x0000_7FFF_FFFF_FFFF;"));
    assert!(policy.contains("MAX_COPY_SIZE: usize = 64 * 1024 * 1024;"));
    let serve = include_str!("../../../../src/smp/serve.rs");
    assert!(serve.contains("pub const SERVE_UNIT: usize = 64 * 1024;"));
    assert_eq!(crate::smp::SERVE_UNIT, 64 * 1024);
}
