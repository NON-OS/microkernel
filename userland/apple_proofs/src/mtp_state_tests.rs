// NONOS Operating System (AGPL-3.0-or-later)
//! What the screen says of the built-in keyboard: every way it can stand
//! still has a sentence that fits and a code no other has, silence names the
//! step it came after, and only an enabled keyboard says nothing.

use std::collections::BTreeSet;

use crate::apple::coproc_memory::CoprocMemory;
use crate::apple::dchid_start::{Iface, Phase as Of};
use crate::apple::mtp_bring_up::{BringUp, BringUpError, Came};
use crate::apple::mtp_state::{Off, Reached};
use crate::apple::mtp_state_words::{words, DRIVER_ENDED, WORDS_MAX};
use crate::apple::rtkit_session::SessionError;
use crate::asc_mailbox_tests::Model;
use crate::coproc_memory_tests::{Frames, Space, WINDOW};

const STEPS: [Reached; 9] = [
    Reached::Nothing,
    Reached::Started,
    Reached::Hello,
    Reached::Endpoints,
    Reached::Running,
    Reached::Named,
    Reached::Enabling,
    Reached::NotEnabled,
    Reached::Enabled,
];
const ENDS: [Off; 13] = [
    Off::Unread,
    Off::NoDart,
    Off::Tree,
    Off::NoAsc,
    Off::NoDomain,
    Off::Attach,
    Off::NoMemory,
    Off::Windows,
    Off::NothingThere,
    Off::Crashed,
    Off::Buffer,
    Off::Refused,
    Off::Transport,
];

fn code(said: &str) -> &str {
    said.rsplit_once(" (").expect("a code").1.trim_end_matches(')')
}

#[test]
fn every_standstill_has_its_own_code_and_a_sentence_that_fits() {
    let late = [Reached::Started, Reached::Hello, Reached::Endpoints];
    let said = STEPS.iter().filter_map(|&r| words(r, None));
    let said = said.chain(ENDS.iter().filter_map(|&o| words(Reached::Running, Some(o))));
    let said: Vec<_> =
        said.chain(late.iter().filter_map(|&r| words(r, Some(Off::Timeout)))).collect();
    assert_eq!(said.len(), 8 + ENDS.len() + late.len());
    assert_eq!(said.iter().map(|s| code(s)).collect::<BTreeSet<_>>().len(), said.len());
    for s in said {
        assert!(s.len() <= WORDS_MAX && s.starts_with("built-in: "), "{s}");
    }
    assert_eq!(words(Reached::Enabled, None), None);
    assert!(words(Reached::Enabled, Some(Off::Crashed)).is_some(), "up once and off now");
}

#[test]
fn the_step_reached_follows_the_handshake() {
    let model = Model::new(16);
    let mut memory = CoprocMemory::new(Space::default(), Frames::default(), WINDOW).unwrap();
    let mut waking = BringUp::listen(&model, 0);
    assert_eq!(Reached::from(waking.phase()), Reached::Started);
    for (says, then) in [
        ((1 << 52 | 12 << 16 | 11, 0), Reached::Hello),
        ((8 << 52 | 1 << 51, 0), Reached::Endpoints),
        ((7 << 52 | 0x20, 0), Reached::Endpoints),
    ] {
        model.to_ap.borrow_mut().push_back(says);
        let Ok(Came::Waking(w)) = waking.step(&mut memory, 1) else { panic!("{then:?}") };
        waking = w;
        assert_eq!(Reached::from(waking.phase()), then);
    }
    assert_eq!(waking.power(), (0x20, 0), "as it came, and none of this side");
}

fn iface(name: &str, phase: Of) -> Option<Iface> {
    let mut i = Iface { name: [0; 16], name_len: name.len(), phase, gpio: None };
    i.name[..name.len()].copy_from_slice(name.as_bytes());
    Some(i)
}

#[test]
fn of_what_the_transport_names_only_the_keyboard_counts() {
    assert_eq!(Reached::of(&[None, iface("multi-touch", Of::Ready)]), Reached::Running);
    for (phase, then) in [
        (Of::Announcing, Reached::Named),
        (Of::Enabling, Reached::Enabling),
        (Of::Failed, Reached::NotEnabled),
        (Of::Enabled, Reached::Enabled),
        (Of::Ready, Reached::Enabled),
    ] {
        assert_eq!(Reached::of(&[iface("stm", Of::Failed), None, iface("keyboard", phase)]), then);
    }
}

#[test]
fn a_crash_and_a_buffer_it_could_not_have_are_told_apart() {
    let off = |e| Off::from(BringUpError::Session(e));
    assert_eq!(off(SessionError::Crashed), Off::Crashed);
    assert_eq!(off(SessionError::NoBuffer(1)), Off::Buffer);
    assert_eq!(off(SessionError::BadBuffer(1)), Off::Buffer);
    assert_eq!(off(SessionError::Stalled), Off::Refused);
    assert_eq!(Off::from(BringUpError::Timeout), Off::Timeout);
}

#[test]
fn an_ended_driver_has_a_code_of_its_own_and_fits() {
    assert!(DRIVER_ENDED.len() <= WORDS_MAX && DRIVER_ENDED.starts_with("built-in: "));
    let steps = STEPS.iter().flat_map(|&r| [words(r, None), words(r, Some(Off::Timeout))]);
    let ends = ENDS.iter().map(|&o| words(Reached::Running, Some(o)));
    assert!(steps.chain(ends).flatten().all(|s| code(s) != code(DRIVER_ENDED)));
}
