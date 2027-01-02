// NONOS Operating System (AGPL-3.0-or-later)
//! What the DART of MTP stopped is told in place of all that may follow from
//! it, until the keyboard is up, and is read before MTP is taken down.

use std::cell::RefCell;
use std::collections::BTreeSet;

use crate::apple::mtp_hold::{Hold, Looked};
use crate::apple::mtp_kept::Kept;
use crate::apple::mtp_state::{Off, Reached};
use crate::apple::mtp_state_words::{words, WORDS_MAX};
use crate::apple::rtkit_session::{Buffers, Named};

const STATE: &str = include_str!("../../../src/arch/aarch64/apple/mtp/state.rs");
const DRIVER: &str = include_str!("../../../src/arch/aarch64/apple/mtp/driver.rs");

fn kept(reached: Reached, off: Option<Off>, stop: Option<Off>) -> Kept {
    let mut k = Kept::EMPTY;
    k.reached(reached);
    off.into_iter().for_each(|why| k.off(why));
    stop.into_iter().for_each(|why| assert!(k.looked(Some(why))));
    k
}

#[test]
fn a_fault_is_told_first_and_the_first_one_stays() {
    let stops = [Off::OwnFirmware, Off::OtherStream, Off::NotGiven, Off::NotLet];
    let mut codes = BTreeSet::new();
    for stop in stops {
        let said = words(Reached::Started, Some(stop)).unwrap();
        assert!(said.len() <= WORDS_MAX && said.starts_with("built-in: "), "{said}");
        codes.insert(said);
        for (reached, off) in [
            (Reached::Started, None),
            (Reached::Started, Some(Off::Timeout)),
            (Reached::Running, None),
        ] {
            assert_eq!(kept(reached, off, None).waits_for(), words(reached, off));
            assert!(kept(reached, off, None).wants_fault());
            let mut k = kept(reached, off, Some(stop));
            assert!(!k.wants_fault());
            assert!(!k.looked(Some(Off::Timeout)));
            assert_eq!(k.waits_for(), Some(said));
        }
    }
    assert_eq!(codes.len(), stops.len());
}

#[test]
fn a_fault_of_before_does_not_hide_a_crash_once_the_keyboard_is_up() {
    let mut k = kept(Reached::Running, None, Some(Off::NotGiven));
    k.reached(Reached::Enabled);
    assert_eq!(k.waits_for(), None);
    k.off(Off::Crashed);
    assert!(k.waits_for().unwrap().ends_with("(K45)"));
}

#[test]
fn a_fault_once_the_keyboard_is_up_is_wanted_once_and_leaves_the_screen_alone() {
    for before in [None, Some(Off::NotGiven)] {
        let mut k = kept(Reached::Running, None, before);
        k.reached(Reached::Enabled);
        assert!(k.wants_fault(), "the log lacks one of a keyboard that is up");
        assert!(!k.looked(None));
        k.reached(Reached::Enabled);
        assert!(k.looked(Some(Off::OwnFirmware)));
        assert_eq!((k.waits_for(), k.wants_fault()), (None, false));
        for reached in [Reached::Enabled, Reached::Unready, Reached::Enabled] {
            k.reached(reached);
            assert!(!k.wants_fault(), "a keyboard that comes and goes fills no log");
        }
        k.off(Off::Crashed);
        assert!(k.waits_for().unwrap().ends_with("(K45)"));
    }
}

#[test]
fn the_end_of_mtp_is_looked_at_whatever_was_told() {
    let end = &STATE[STATE.find("pub(super) fn look_at_end() {").unwrap()..];
    let end = &end[..end.find("\n}").unwrap()];
    assert!(end.contains("say_fault(found);") && !end.contains("if"));
    assert!(DRIVER.contains("look: state::look_at_end,"));
}

thread_local!(static ORDER: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) });

struct End;

impl Buffers for End {
    fn give(&mut self, _: u8, bytes: u64, at: Option<u64>) -> Option<u64> {
        Some(bytes + at?)
    }
}

impl Hold for End {
    fn release(&mut self) -> usize {
        ORDER.with_borrow_mut(|o| o.push("end"));
        3
    }
}

#[test]
fn the_dart_is_looked_at_before_mtp_is_taken_down() {
    let look = || ORDER.with_borrow_mut(|o| o.push("look"));
    let mut held = Looked { held: End, look, named: |_, _, _| Named::Own };
    assert_eq!(held.give(1, 2, Some(4)), Some(6));
    assert!(ORDER.with_borrow(Vec::is_empty));
    assert_eq!(held.release(), 3);
    assert_eq!(ORDER.take(), ["look", "end"]);
}
