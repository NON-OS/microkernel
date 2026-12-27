//! When to try, and when to stop trying.
//!
//! Only while nothing is bound: a link that is already up is left alone, but
//! once autojoin is done it is looked at, and a rejoin after it was lost (never
//! one the person left) runs whatever is bound (the Wi-Fi port stays bound). What is due comes
//! from `machine`; every call made here waits at most `CALL_MS`, so the serve
//! loop goes back to its clients within a few of those. A join the driver is
//! still running is watched on later ticks, never waited for.

use spin::Mutex;

use super::attempt::attempt;
use super::link::look;
use super::machine::{Due, Machine, Step};
use super::relink::{hear, rejoin_pass, watch};
use super::saved::forget_saved;

static MACHINE: Mutex<Machine> = Mutex::new(Machine::new());

/// Said once a boot, the first time a pass finds no Wi-Fi card.
pub(super) const NO_CARD: &[u8] =
    b"[NET-CORE] no Wi-Fi card has started; saved Wi-Fi networks are joined once one does\n";

pub fn tick(now: i64) {
    let mut m = MACHINE.lock();
    match m.due(now) {
        // A lookup only: a card that starts brings its pass forward.
        Due::Nothing if m.waiting_for_card() && nonos_wifi_client::find().is_some() => {
            m.card_seen(now)
        }
        Due::Nothing if m.link_due(now) => look(&mut m, now),
        // A rejoin waiting out its back-off: the network heard again is
        // joined at once (`hear`).
        Due::Nothing if m.hear_due(now) => hear(&mut m, now),
        Due::Nothing => {}
        Due::Attempt if !m.rejoining() && crate::setup::bound_port() != 0 => m.bound(now),
        Due::Attempt => {
            let rejoin = m.rejoining();
            let step = if rejoin { rejoin_pass() } else { attempt(m.tried(), None) };
            m.after_attempt(now, step);
            if step == Step::NoCard && m.say_no_card() {
                say(NO_CARD);
            }
            if m.done() && !matches!(step, Step::Answered { joined: true, .. }) {
                if rejoin {
                    say(b"[NET-CORE] Wi-Fi network not joined again; join it from Settings\n");
                }
            }
            if step == Step::NoneInRange && m.say_rest() {
                say(b"[NET-CORE] no saved Wi-Fi network in range yet; still looking\n");
            }
        }
        Due::Watch => watch(&mut m, now),
    }
    // The passphrases are kept only while autojoin may still use them, and
    // read again after a rest rather than held through it.
    if m.done() || m.resting() {
        forget_saved();
    }
}

pub(super) fn say(line: &[u8]) {
    let _ = nonos_libc::slice::bytes::debug_line(line.as_ref());
}
