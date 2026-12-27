// NONOS Operating System (AGPL-3.0-or-later)
//! The Power key full screen: it asks to power off, Esc takes the question
//! down, Enter asks the power service; while the disk is written it asks
//! nothing and the warning says why; a windowed installer leaves it alone.

use install_screen_proofs::install::event::on_event;
use install_screen_proofs::install::full;
use install_screen_proofs::install::state::{Choice, Screen, State};
use install_screen_proofs::install::ui::keys::keys;
use nonos_app_skeleton::{EventOutcome, InputEvent, InputKind, KEY_ENTER, KEY_ESC, KEY_POWER};

use crate::cases::{confirm, update, writing};
use nonos_blk_client::Contents;

use crate::machine::state;

fn on_key(s: &mut State, code: u32) -> EventOutcome {
    let (kind, flags) = (InputKind::KeyDown, 0);
    let (x, y, delta_x, delta_y, timestamp_ns) = (0, 0, 0, 0, 0);
    on_event(s, InputEvent { kind, flags, code, x, y, delta_x, delta_y, timestamp_ns })
}

#[test]
fn the_power_key_full_screen_asks_and_esc_takes_the_question_down() {
    full::set(true, true);
    let mut s = state(Screen::Disks);
    assert!(matches!(on_key(&mut s, KEY_POWER), EventOutcome::Repaint));
    let (offered, warning) = keys(&s);
    assert_eq!(warning, "Power off?");
    assert_eq!(offered, [("Enter", "Power off and wipe memory"), ("Esc", "Cancel")]);
    assert!(matches!(on_key(&mut s, u32::from(b'r')), EventOutcome::Idle), "the question holds");
    assert!(matches!(on_key(&mut s, KEY_ESC), EventOutcome::Repaint));
    assert!(s.screen == Screen::Disks && !s.asking_off, "Esc left the disks as they were");
    on_key(&mut s, KEY_POWER);
    // No power service here: the power-off comes back, as a refused one does.
    assert!(matches!(on_key(&mut s, KEY_ENTER), EventOutcome::Repaint));
    assert!(
        !s.asking_off && s.notice.as_deref().is_some_and(|n| n.starts_with("power-off refused"))
    );
}

#[test]
fn the_power_key_asks_nothing_while_the_disk_is_written_and_says_why() {
    full::set(true, true);
    for mut s in [
        writing(confirm(Contents::OtherGpt, ""), 40),
        writing(update(Choice::Update, true, ""), 40),
    ] {
        assert_eq!(keys(&s).1, "Do not power off");
        assert!(matches!(on_key(&mut s, KEY_POWER), EventOutcome::Repaint));
        assert!(!s.asking_off, "no question during the write");
        assert_eq!(keys(&s).1, "Power off waits until the disk is written");
        assert!(keys(&s).0.iter().any(|k| k.0 == "Esc"), "the write can still be stopped");
    }
}

#[test]
fn a_windowed_installer_leaves_the_power_key_to_the_desktop() {
    full::set(false, true);
    let mut s = state(Screen::Disks);
    assert!(matches!(on_key(&mut s, KEY_POWER), EventOutcome::Idle));
    assert!(!s.asking_off && !s.off_refused);
}
