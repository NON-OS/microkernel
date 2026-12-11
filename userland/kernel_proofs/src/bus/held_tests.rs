// NONOS Operating System (AGPL-3.0-or-later)
// The address a BAR already holds, read as the assignment pass reads it: a
// 64-bit BAR firmware placed above 4 GiB is held, not free to move.
use super::held::held_address;

#[test]
fn a_64_bit_bar_above_4_gib_is_held() {
    // virtio on QEMU virt under edk2: BAR4 at 0x80_0000_4000, prefetchable
    // 64-bit memory, so the low dword carries the flags 0xC alone.
    assert_eq!(held_address(0x0000_400C, Some(0x80), false), 0x80_0000_4000);
    assert_eq!(held_address(0x0000_000C, Some(0x80), false), 0x80_0000_0000);
}

#[test]
fn an_empty_bar_is_free_whatever_its_flags() {
    assert_eq!(held_address(0x0000_000C, Some(0), false), 0);
    assert_eq!(held_address(0x0000_0000, None, false), 0);
    assert_eq!(held_address(0x0000_0001, None, true), 0);
}

#[test]
fn the_type_bits_are_never_part_of_the_address() {
    assert_eq!(held_address(0x1000_200F, None, false), 0x1000_2000);
    assert_eq!(held_address(0x0000_C003, None, true), 0x0000_C000);
    assert_eq!(held_address(0xFFFF_FFFF, Some(0xFFFF_FFFF), false), 0xFFFF_FFFF_FFFF_FFF0);
}
