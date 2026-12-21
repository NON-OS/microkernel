// NONOS Operating System (AGPL-3.0-or-later)
//! An open panel from the keyboard: every Special Character row is picked by
//! Down and Enter alone, and a panel that picks nothing closes on any key.

use nonos_app_skeleton::{KEY_DOWN, KEY_ENTER, KEY_ESC, KEY_UP};

use super::panel::{panel_key, PanelKey};
use super::specials::SPECIALS;

#[test]
fn every_special_character_is_picked_from_the_keyboard() {
    let n = SPECIALS.len();
    for want in 0..n {
        let mut held = None;
        for _ in 0..=want {
            held = match panel_key(n, held, KEY_DOWN) {
                PanelKey::Hold(h) => h,
                k => panic!("down gave {k:?}"),
            };
        }
        assert_eq!(panel_key(n, held, KEY_ENTER), PanelKey::Pick(want));
    }
}

#[test]
fn the_held_row_wraps_and_other_keys_close() {
    let n = SPECIALS.len();
    assert_eq!(panel_key(n, None, KEY_UP), PanelKey::Hold(Some(n - 1)));
    assert_eq!(panel_key(n, Some(n - 1), KEY_DOWN), PanelKey::Hold(Some(0)));
    assert_eq!(panel_key(n, None, KEY_ENTER), PanelKey::Hold(None));
    assert_eq!(panel_key(n, Some(0), KEY_ESC), PanelKey::Close);
    for k in [KEY_DOWN, KEY_ENTER, u32::from(b'q')] {
        assert_eq!(panel_key(0, None, k), PanelKey::Close);
    }
}
