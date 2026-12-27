// NONOS Operating System (AGPL-3.0-or-later)
//! The Done screen full screen: Esc stays put while a restart is to come,
//! and leads to the desktop once a restart was asked and came back.

use install_screen_proofs::install::event::on_event;
use install_screen_proofs::install::full;
use install_screen_proofs::install::state::{Screen, State};
use install_screen_proofs::install::ui::keys::keys;
use nonos_app_skeleton::{EventOutcome, InputEvent, InputKind, KEY_ENTER, KEY_ESC};

use crate::machine::state;

fn on_key(s: &mut State, code: u32) -> EventOutcome {
    let (kind, flags) = (InputKind::KeyDown, 0);
    let (x, y, delta_x, delta_y, timestamp_ns) = (0, 0, 0, 0, 0);
    on_event(s, InputEvent { kind, flags, code, x, y, delta_x, delta_y, timestamp_ns })
}

#[test]
fn a_refused_restart_full_screen_leaves_esc_to_the_desktop() {
    full::set(true, true);
    let mut s = state(Screen::Done);
    assert!(keys(&s).0.iter().all(|k| k.0 != "Esc"), "no leaving before a restart");
    assert!(matches!(on_key(&mut s, KEY_ESC), EventOutcome::Idle));
    // No power service here: the restart comes back, as a refused one does.
    assert!(matches!(on_key(&mut s, KEY_ENTER), EventOutcome::Repaint));
    let notice = s.notice.clone().expect("said");
    assert!(notice.starts_with("restart refused") && notice.contains("Esc leaves"), "{notice}");
    assert!(keys(&s).0.contains(&("Esc", "Leave to the desktop")));
    assert!(matches!(on_key(&mut s, KEY_ESC), EventOutcome::Close));
}
