//! Partial redraws must produce the final menu at each supported release size.

use boot_screen_proofs::bootmenu::{default_entry, paint, paint_updates, step};
use boot_screen_proofs::loader::file::BootDevice;
use boot_screen_proofs::screen::shoot;

use crate::menu_frame::machine;

#[test]
fn selection_and_countdown_match_a_full_redraw() {
    let security = machine();
    let selected = step(default_entry(), true);
    for (width, height) in [(1920, 1080), (3840, 2160)] {
        let fresh = shoot(width, height, 0, || {
            paint(selected, 9, 10, &security, BootDevice::UsbStick);
        });
        let updated = shoot(width, height, 0, || paint_updates(&security, selected, 9));
        let difference = fresh.px.iter().zip(&updated.px).position(|(a, b)| a != b);
        assert_eq!(difference, None, "first differing pixel at {width}x{height}");
    }
}

#[test]
fn decoded_keys_change_selection_and_only_enter_activates() {
    use boot_screen_proofs::bootmenu::{navigate, Nav, ENTRY_COUNT};

    let last = ENTRY_COUNT - 1;
    for (key, selected, expected) in [
        (Nav::First, last, (0, false)),
        (Nav::Last, 0, (last, false)),
        (Nav::Jump(1), 0, (1, false)),
        (Nav::Jump(ENTRY_COUNT), 0, (0, false)),
        (Nav::Enter, last, (last, true)),
        (Nav::Stop, last, (last, false)),
        (Nav::None, last, (last, false)),
    ] {
        assert_eq!(navigate(selected, key), Some(expected));
    }
    assert_eq!(navigate(ENTRY_COUNT, Nav::Enter), None);
}

#[test]
fn framebuffer_masks_count_distinct_bits() {
    use boot_screen_proofs::display::gop::mask_bits;

    assert_eq!(mask_bits(0xf800, 0x07e0, 0x001f, 0), 16);
    assert_eq!(mask_bits(0xff, 0xff, 0xff, 0), 8);
}
