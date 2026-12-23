// NONOS Operating System (AGPL-3.0-or-later)
//! When the keys are read: the lid and button ten times a second whatever the
//! battery does, the battery whole every half minute however slow the
//! passes; and a key whose answer is lost, late, refused or of a wrong size
//! is not known until it is read again.

use crate::apple::smc_keys::Key;
use crate::apple::smc_link::Told;
use crate::apple::smc_poll::LOST_MAX;
use crate::apple::smc_rounds::{BATTERY_NS, LID_BUTTON_NS};
use crate::smc_link_model::{run, Machine, PASS};
use crate::smc_model::Fault;

const S: u64 = 1_000_000_000;

fn at(told: &[(u64, Told)], what: Told) -> Vec<u64> {
    told.iter().filter(|t| t.1 == what).map(|t| t.0).collect()
}

#[test]
fn the_lid_and_button_are_read_through_a_battery_round() {
    let m = Machine::laptop();
    let (told, end) = run(&mut m.wake(), &m, 0, 100 * S);
    assert_eq!(end, None);
    let lid = at(&told, Told::LidButton);
    assert!(lid.windows(2).all(|w| w[1] - w[0] <= LID_BUTTON_NS + 3 * PASS), "{lid:?}");
    let battery = at(&told, Told::Battery);
    assert_eq!(battery.len(), 4, "{battery:?}");
    assert!(battery[0] < S, "the first at once");
    assert!(battery.windows(2).all(|w| (BATTERY_NS..BATTERY_NS + S).contains(&(w[1] - w[0]))));
}

#[test]
fn slow_passes_starve_neither() {
    let m = Machine::laptop();
    let mut link = m.wake();
    let (mut lid, mut battery) = (0, 0);
    for pass in 0..80 {
        for _ in 0..4 {
            match link.step(pass * S / 4).unwrap() {
                Told::Nothing => break,
                Told::LidButton => lid += 1,
                Told::Battery => battery += 1,
                Told::Up => {}
            }
        }
        m.serve();
    }
    assert!(lid >= 10 && battery == 1, "{lid} {battery}");
}

#[test]
fn a_bad_answer_makes_a_key_unknown_until_it_is_read_again() {
    for f in [Fault::Lose, Fault::Late, Fault::WrongId, Fault::WrongSize, Fault::Refuse] {
        let m = Machine::laptop();
        m.smc.borrow_mut().fault(b"MSLD", f);
        let mut link = m.wake();
        let mut states = Vec::new();
        for pass in 0..100 {
            let (told, end) = run(&mut link, &m, pass * PASS, (pass + 1) * PASS);
            assert_eq!(end, None);
            if told.iter().any(|t| t.1 == Told::LidButton) {
                states.push(link.got(Key::Lid).is_some());
            }
            let held: Vec<_> = m.smc.borrow_mut().held.drain(..).collect();
            if pass > 40 {
                m.smc.borrow_mut().to_ap.extend(held);
            } else {
                m.smc.borrow_mut().held.extend(held);
            }
        }
        assert!(!states[0] && states[1..].iter().all(|&s| s), "{states:?}");
        assert!(link.got(Key::PowerButton).is_some());
    }
}

#[test]
fn an_smc_that_falls_silent_is_asked_no_more_and_nothing_stays_known() {
    let m = Machine::laptop();
    let mut link = m.wake();
    run(&mut link, &m, 0, 2 * S);
    m.smc.borrow_mut().dead = true;
    let before = m.asked.borrow().len();
    let (_, end) = run(&mut link, &m, 2 * S, 60 * S);
    assert_eq!((end, m.asked.borrow().len() - before), (None, usize::from(LOST_MAX)));
    for k in [Key::Lid, Key::PowerButton, Key::Voltage, Key::Percent, Key::External] {
        assert_eq!(link.got(k), None, "{k:?}");
    }
}
