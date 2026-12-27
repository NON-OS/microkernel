// NONOS Operating System (AGPL-3.0-or-later)
//! A lock record the disk never gives: past the deadline the screen says it
//! cannot be read and offers Try again and Power off, stays locked, keeps
//! whatever it holds, and a late answer is taken as an answer in time.

use nonos_app_skeleton::{KEY_LEFT, KEY_RIGHT, KEY_TAB};

use crate::shell_lock::keys::KEY_ENTER;
use crate::shell_lock::route::{route, Locked, Seen};
use crate::shell_lock::unread::{buttons, Act, Unread, DEADLINE_MS};
use crate::shell_lock::Lock;

const START: &str = include_str!("../../../../capsule_desktop_shell/src/server/lock/start.rs");
const CHECK: &str = include_str!("../../../../capsule_desktop_shell/src/server/lock/check.rs");
const TICK: &str = include_str!("../../../../capsule_desktop_shell/src/server/lock/tick.rs");
const SCREEN: &str = include_str!("../../../../capsule_desktop_shell/src/render/lock/screen.rs");

fn body<'a>(src: &'a str, head: &str) -> &'a str {
    let at = src.find(head).unwrap_or_else(|| panic!("missing {head}"));
    &src[at..src[at..].find("\n}\n").map_or(src.len(), |e| at + e)]
}

#[test]
fn the_buttons_come_at_the_deadline_and_not_before() {
    let mut u = Unread::default();
    assert!(!u.tick(true, 1_000), "the wait begins");
    assert!(!u.past(1_000 + DEADLINE_MS - 1));
    assert!(u.tick(true, 1_000 + DEADLINE_MS), "the deadline passed");
    assert!(u.past(1_000 + DEADLINE_MS));
    assert!(!u.tick(true, 1_000 + DEADLINE_MS * 3), "said once");
}

#[test]
fn a_late_answer_takes_the_buttons_away_and_the_field_back() {
    let mut u = Unread::default();
    u.tick(true, 0);
    assert!(u.tick(true, DEADLINE_MS));
    let key = Seen::Key { power: false, system: false, chord: false };
    assert_eq!(route(key, false, u.past(DEADLINE_MS)), Locked::Buttons);
    assert!(u.tick(false, DEADLINE_MS + 5), "the record came");
    assert!(!u.past(DEADLINE_MS * 9));
    assert_eq!(route(key, false, u.past(DEADLINE_MS + 5)), Locked::Field);
    assert_eq!(route(Seen::Press, false, false), Locked::Drop);
}

#[test]
fn try_again_counts_the_wait_afresh() {
    let mut u = Unread::default();
    u.tick(true, 0);
    assert!(u.past(DEADLINE_MS));
    u.again(DEADLINE_MS + 10);
    assert!(!u.past(DEADLINE_MS + 10 + DEADLINE_MS - 1));
    assert!(u.past(DEADLINE_MS + 10 + DEADLINE_MS));
}

#[test]
fn the_keys_and_a_press_choose_between_the_two_buttons() {
    let mut u = Unread::default();
    assert_eq!(u.key(KEY_ENTER), Some(Act::TryAgain), "the ring starts on Try again");
    assert_eq!(u.key(KEY_TAB), None);
    assert_eq!(u.key(KEY_ENTER), Some(Act::PowerOff));
    u.key(KEY_LEFT);
    assert_eq!(u.focused(), Act::TryAgain);
    u.key(KEY_RIGHT);
    assert_eq!(u.focused(), Act::PowerOff);
    assert_eq!(u.key(u32::from(b'a')), None, "a letter does nothing here");
    let field = (700, 500, 520, 60);
    let [again, off] = buttons(field);
    assert!(again.0 + again.2 < off.0, "a gap between them");
    assert!(off.0 + off.2 <= field.0 + field.2 && again.0 >= field.0);
    assert_eq!(u.press(field, again.0 + 1, again.1 + 1), Some(Act::TryAgain));
    assert_eq!(u.press(field, off.0 + off.2 - 1, off.1 + off.3 - 1), Some(Act::PowerOff));
    assert_eq!(u.press(field, again.0 + again.2 + 1, again.1 + 1), None, "the gap");
    assert_eq!(u.press(field, 0, 0), None);
}

#[test]
fn the_deadline_never_opens_the_lock_nor_drops_the_record() {
    let mut lock = Lock::default();
    lock.screen.lock();
    lock.unread.tick(lock.verifier.waiting(), 0);
    lock.unread.tick(lock.verifier.waiting(), DEADLINE_MS * 4);
    assert!(lock.screen.covers() && lock.verifier.waiting());
    let again = body(START, "pub(super) fn again(");
    let input = body(CHECK, "fn buttons_input(");
    for (name, code) in [("again", again), ("buttons_input", input)] {
        for never in ["screen.open", "set_disk", "release(", "Disk::Absent", "known"] {
            assert!(!code.contains(never), "{name} holds {never}");
        }
    }
    assert!(again.contains("refresh(ctx);") && again.contains("disk(ctx);"));
    assert!(input.contains(
        "Some(Act::PowerOff) => {\n            crate::server::handlers::power_off::ask(ctx);"
    ));
    assert!(TICK.contains("if ctx.lock.unread.tick(ctx.lock.verifier.waiting(), now_ms)"));
    assert!(SCREEN.contains("ctx.lock.verifier.waiting() && ctx.lock.unread.past(mk_uptime_ms())"));
    assert!(SCREEN.contains("return (String::from(words::UNREADABLE), warn);"));
}
