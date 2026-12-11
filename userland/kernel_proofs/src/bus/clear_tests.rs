// NONOS Operating System (AGPL-3.0-or-later)
// The window carve around ranges firmware already placed BARs in: what it
// returns is size-aligned, inside the window and clear of every held range.
use super::clear::carve_clear;

/// QEMU virt under edk2: the three 32-bit BAR1 pages firmware placed at the
/// bottom of the 0x1000_0000 window.
const FIRMWARE: [(u64, u64); 3] =
    [(0x1000_0000, 0x1000_1000), (0x1000_1000, 0x1000_2000), (0x1000_2000, 0x1000_3000)];

fn clear_of(base: u64, next: u64, held: &[(u64, u64)]) -> bool {
    held.iter().all(|&(start, end)| next <= start || end <= base)
}

#[test]
fn a_bar_lands_past_what_firmware_holds() {
    let (base, next) = carve_clear(0x1000_0000, 0x3EFF_0000, 0x4000, &FIRMWARE).unwrap();
    assert_eq!(base, 0x1000_4000);
    assert_eq!(next, 0x1000_8000);
    assert!(clear_of(base, next, &FIRMWARE));
}

#[test]
fn with_nothing_held_it_is_the_plain_carve() {
    assert_eq!(
        carve_clear(0x1000_0000, 0x2000_0000, 0x1000, &[]),
        Some((0x1000_0000, 0x1000_1000))
    );
}

#[test]
fn a_window_whose_room_is_held_gives_nothing() {
    let held = [(0x1000_0000, 0x1001_0000)];
    assert_eq!(carve_clear(0x1000_0000, 0x1001_0000, 0x1000, &held), None);
}

#[test]
fn every_result_is_aligned_inside_the_window_and_clear() {
    let held = [(0x2000, 0x2800), (0x9000, 0xB000), (0x1_2000, 0x1_3000)];
    for size in [0x100u64, 0x1000, 0x2000, 0x4000, 0x8000] {
        for cursor in (0..0x1_4000u64).step_by(0x700) {
            if let Some((base, next)) = carve_clear(cursor, 0x2_0000, size, &held) {
                assert_eq!(base % size, 0, "{cursor:#x} {size:#x}");
                assert!(base >= cursor && next <= 0x2_0000, "{cursor:#x} {size:#x}");
                assert!(clear_of(base, next, &held), "{cursor:#x} {size:#x}");
            }
        }
    }
}
