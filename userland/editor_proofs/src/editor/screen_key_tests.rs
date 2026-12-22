// NONOS Operating System (AGPL-3.0-or-later)
//! Home and Settings from the keyboard: Ctrl+1 to Ctrl+3 show the activity
//! bar's rows in its order from any screen, Esc on Home or Settings goes back
//! to the editor, and neither key does with another modifier held.

use nonos_app_skeleton::{KEY_ESC, MOD_ALT, MOD_CAPS, MOD_CTRL, MOD_SHIFT};

use crate::editor::activity_bar::ROWS;
use crate::editor::screen::Screen;
use crate::editor::screen_key::screen_key;

const ALL: [Screen; 3] = [Screen::Editor, Screen::Home, Screen::Settings];

#[test]
fn ctrl_and_a_digit_show_each_row_of_the_bar_in_its_order() {
    for now in ALL {
        for (i, &(screen, _)) in ROWS.iter().enumerate() {
            let code = 0x31 + i as u32;
            assert!(screen_key(code, MOD_CTRL, now) == Some(screen), "Ctrl+{}", i + 1);
            assert!(screen_key(code, MOD_CTRL | MOD_CAPS, now) == Some(screen), "Caps Lock");
            for other in [0, MOD_CTRL | MOD_SHIFT, MOD_CTRL | MOD_ALT] {
                assert!(screen_key(code, other, now).is_none(), "{other:#x}+{}", i + 1);
            }
        }
        assert!(screen_key(0x31 + ROWS.len() as u32, MOD_CTRL, now).is_none());
        assert!(screen_key(0x30, MOD_CTRL, now).is_none(), "Ctrl+0 stays the zoom");
    }
}

#[test]
fn esc_leaves_home_and_settings_for_the_editor_only() {
    assert!(screen_key(KEY_ESC, 0, Screen::Home) == Some(Screen::Editor));
    assert!(screen_key(KEY_ESC, 0, Screen::Settings) == Some(Screen::Editor));
    assert!(screen_key(KEY_ESC, 0, Screen::Editor).is_none(), "the document keeps Esc");
    for held in [MOD_SHIFT, MOD_CTRL, MOD_ALT] {
        assert!(screen_key(KEY_ESC, held, Screen::Home).is_none(), "Esc with {held:#x}");
    }
}
