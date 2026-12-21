// NONOS Operating System (AGPL-3.0-or-later)
//! The menu bar from the keyboard: F10 opens it, and every row of every
//! title, the ones with no shortcut of their own included, is run by arrows
//! and Enter alone.

use nonos_app_skeleton::{KEY_DOWN, KEY_ENTER, KEY_ESC, KEY_LEFT, KEY_RIGHT, KEY_UP};

use super::items::{items, TITLES};
use super::keys::{menu_key, Keyed, KEY_F10};

fn press(open: Option<usize>, row: Option<usize>, keys: &[u32]) -> Keyed {
    let (mut open, mut row) = (open, row);
    let mut last = Keyed::Pass;
    for &k in keys {
        last = menu_key(open, row, k);
        (open, row) = match last {
            Keyed::Open(t, r) => (Some(t), r),
            _ => (None, None),
        };
    }
    last
}

#[test]
fn f10_opens_the_first_title_on_its_first_row_and_other_keys_pass() {
    assert_eq!(press(None, None, &[KEY_F10]), Keyed::Open(0, Some(0)));
    for k in [KEY_DOWN, KEY_ENTER, KEY_ESC, u32::from(b'a')] {
        assert_eq!(menu_key(None, None, k), Keyed::Pass);
    }
}

#[test]
fn every_row_runs_from_the_keyboard() {
    for t in 0..TITLES.len() {
        let live: Vec<usize> = (0..items(t).len()).filter(|&r| items(t)[r].live()).collect();
        assert!(!live.is_empty(), "{} has no row", TITLES[t]);
        for (k, &r) in live.iter().enumerate() {
            let mut keys = vec![KEY_F10];
            keys.extend(core::iter::repeat_n(KEY_RIGHT, t));
            keys.extend(core::iter::repeat_n(KEY_DOWN, k));
            keys.push(KEY_ENTER);
            assert_eq!(press(None, None, &keys), Keyed::Run(t, r), "{} row {r}", TITLES[t]);
        }
    }
}

#[test]
fn the_arrows_wrap_and_any_other_key_closes() {
    let last = TITLES.len() - 1;
    assert_eq!(press(Some(0), Some(0), &[KEY_LEFT]), Keyed::Open(last, Some(0)));
    assert_eq!(press(Some(last), None, &[KEY_RIGHT]), Keyed::Open(0, Some(0)));
    let rows = items(0).len();
    assert_eq!(press(Some(0), Some(0), &[KEY_UP]), Keyed::Open(0, Some(rows - 1)));
    for k in [KEY_ESC, KEY_F10, u32::from(b'x')] {
        assert_eq!(menu_key(Some(2), Some(1), k), Keyed::Closed);
    }
    assert_eq!(menu_key(Some(2), None, KEY_ENTER), Keyed::Open(2, None));
}
