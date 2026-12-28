// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel's one SMC session against a whole model SMC: it comes up and
//! then only reads, four bytes at most; it waits for nobody; and an SMC
//! that is silent, never stops talking, asks for RAM or crashes ends it.

use crate::apple::rtkit::ep;
use crate::apple::rtkit_session::{Buffers, SessionError};
use crate::apple::smc::{Smc, ENDPOINT};
use crate::apple::smc_first_read as first_read;
use crate::apple::smc_keys::Key;
use crate::apple::smc_link::{LinkError, Told, BRING_UP_NS, MESSAGES_MAX};
use crate::apple::smc_own_memory::OwnMemory;
use crate::apple::smc_rounds::BATTERY_NS;
use crate::apple::smc_value::Value;
use crate::smc_link_model::{mgmt, request, run, Machine, PASS, RAM, SHMEM};

const S: u64 = 1_000_000_000;
const SMC: u64 = ENDPOINT as u64;

fn count(told: &[(u64, Told)], what: Told) -> usize {
    told.iter().filter(|t| t.1 == what).count()
}

#[test]
fn it_comes_up_and_then_only_reads() {
    let m = Machine::laptop();
    let mut link = m.wake();
    let (told, end) = run(&mut link, &m, 0, 2 * S);
    assert_eq!((told[0].1, end, count(&told, Told::Up)), (Told::Up, None, 1));
    assert!(told[0].0 <= 4 * PASS, "{told:?}");
    assert_eq!(count(&told, Told::Battery), 1);
    let asked = m.asked.borrow();
    assert_eq!(asked[0], Smc::initialize());
    assert!(asked[1..].iter().all(|&a| a as u8 == 0x10 && (a >> 16) as u8 <= 4));
    assert_eq!(link.got(Key::Percent), Some(Value::U8(57)));
}

#[test]
fn the_address_it_says_is_that_of_the_answer_to_initialize() {
    let m = Machine::laptop();
    let mut link = m.wake();
    // A notification before the answer is not taken for it.
    m.initialized.borrow_mut().insert(0, 0x7a00_0000_0018);
    assert_eq!(link.buffer(), 0);
    run(&mut link, &m, 0, 2 * S);
    assert_eq!(link.buffer(), SHMEM, "not moved by any later answer");
    assert_eq!(first_read::buffer(link.buffer()).text(), "shared buffer at 0x000000023FE04000");
    assert_eq!(first_read::buffer(u64::MAX).text(), "shared buffer at 0xFFFFFFFFFFFFFFFF");
}

#[test]
fn a_silent_smc_is_given_up_after_the_bring_up_time() {
    let dead = Machine::laptop();
    dead.fifos.to_ap.borrow_mut().clear();
    let mute = Machine::laptop();
    mute.initialized.borrow_mut().clear();
    for m in [dead, mute] {
        let mut link = m.wake();
        let (told, end) = run(&mut link, &m, 0, BRING_UP_NS);
        assert_eq!((told.len(), end), (0, None), "not before");
        assert_eq!(link.step(BRING_UP_NS), Err(LinkError::Timeout));
    }
}

#[test]
fn a_step_that_comes_late_is_not_the_fault_of_the_smc() {
    let m = Machine::laptop();
    let mut link = m.wake();
    assert_eq!(link.step(5 * S), Ok(Told::Nothing));
    m.serve();
    assert_eq!(link.step(60 * S), Ok(Told::Up));
}

#[test]
fn an_smc_that_never_stops_talking_holds_nobody() {
    let m = Machine::laptop();
    m.initialized.borrow_mut().clear();
    let mut link = m.wake();
    let mut steps = 0;
    let end = loop {
        while m.fifos.to_ap.borrow().len() < 40 {
            m.say((0x18, SMC));
        }
        let before = m.fifos.to_ap.borrow().len();
        let r = link.step(BRING_UP_NS);
        assert!(before - m.fifos.to_ap.borrow().len() <= MESSAGES_MAX);
        steps += 1;
        if r != Ok(Told::Nothing) || steps > 1_000 {
            break r;
        }
    };
    assert_eq!((end, steps), (Err(LinkError::Timeout), 64));
}

#[test]
fn only_the_answer_of_initialize_brings_it_up() {
    let m = Machine::laptop();
    m.fifos.to_ap.borrow_mut().push_back((0x7203_0100 << 32 | 0x18, SMC));
    *m.initialized.borrow_mut() = vec![0x7203_0100 << 32 | 0x18, 0x7106_0000 << 32 | 0x18];
    let mut link = m.wake();
    let (told, end) = run(&mut link, &m, 0, S);
    assert_eq!((told.len(), end), (0, None), "a notification is not it");
    m.say((SHMEM, SMC + 1));
    assert_eq!(link.step(S), Ok(Told::Nothing), "nor is one of another endpoint");
    m.say((SHMEM, SMC));
    assert_eq!(link.step(S), Ok(Told::Up));
}

#[test]
fn a_change_of_the_charger_has_the_battery_read_at_once() {
    let m = Machine::laptop();
    let mut link = m.wake();
    let (told, _) = run(&mut link, &m, 0, 10 * S);
    assert_eq!(count(&told, Told::Battery), 1, "not due before {BATTERY_NS}");
    for (word, reads) in [(0x7106_0000, 1), (0x7102_0000, 1), (0x7203_0100, 0), (0x1234_5678, 0)] {
        m.say(((word << 32) | 0x18, SMC));
        let (told, _) = run(&mut link, &m, 10 * S, 12 * S);
        assert_eq!(count(&told, Told::Battery), reads, "{word:#x}");
    }
    let (told, _) = run(&mut link, &m, 12 * S, 45 * S);
    assert_eq!(count(&told, Told::Battery), 1, "and again in its time");
}

#[test]
fn a_request_for_ram_ends_it() {
    let refused = Some(LinkError::Session(SessionError::NoBuffer(ep::CRASHLOG)));
    for at in [0, RAM.0, RAM.0 + RAM.1 - 0x1000, RAM.0 - 0x1000] {
        let m = Machine::laptop();
        m.fifos.to_ap.borrow_mut()[2] = request(2, at);
        let mut link = m.wake();
        assert_eq!(run(&mut link, &m, 0, S).1, refused, "{at:#x}");
        assert!(m.asked.borrow().is_empty(), "nothing was asked of it");
        assert_eq!(link.step(S), Err(LinkError::Session(SessionError::Stopped)));
    }
}

#[test]
fn its_own_memory_is_what_lies_clear_of_all_ram() {
    let mut none = OwnMemory::beside([(0x1000, 0)].into_iter());
    assert_eq!(none.give(1, 0x1000, Some(0x2_0000_0000)), None, "no RAM known: nothing is");
    let mut m = OwnMemory::beside([(0x9000, 0x1000), (0x3000, 0x1000)].into_iter());
    for (at, bytes, ok) in [
        (0x2000, 0x1000, true),
        (0x2000, 0x1001, false),
        (0x3000, 0, false),
        (0x5000, 0x1000, false),
        (0x9fff, 1, false),
        (0xa000, 0x1000, true),
        (u64::MAX, 1, false),
    ] {
        assert_eq!(m.give(1, bytes, Some(at)), ok.then_some(at), "{at:#x}");
    }
    assert_eq!(m.give(1, 0x1000, None), None);
}

#[test]
fn a_crash_ends_it_and_what_was_read_is_kept_to_no_one() {
    let m = Machine::laptop();
    let mut link = m.wake();
    assert_eq!(run(&mut link, &m, 0, S).1, None);
    m.say(request(1, 0x2_3fe0_8000));
    assert_eq!(link.step(S), Err(LinkError::Session(SessionError::Crashed)));
    assert_eq!(link.step(S), Err(LinkError::Session(SessionError::Stopped)));
    let m = Machine::laptop();
    m.fifos.to_ap.borrow_mut()[1] = mgmt(8, (1 << 51) | (1 << ep::CRASHLOG));
    let end = run(&mut m.wake(), &m, 0, S).1;
    assert_eq!(end, Some(LinkError::Session(SessionError::Unannounced(ENDPOINT))));
}
