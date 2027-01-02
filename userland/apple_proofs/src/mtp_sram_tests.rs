// NONOS Operating System (AGPL-3.0-or-later)
//! A buffer MTP names in its own SRAM is agreed to without an answer and
//! without memory given; one named anywhere else ends the session; one that
//! names no address is given as before.

use crate::apple::mtp_sram::named;
use crate::apple::rtkit::ep;
use crate::apple::rtkit_session::{Buffers, Event, Named, SessionError};
use crate::asc_mailbox_tests::Model;
use crate::rtkit_session_tests::{booted, sent, Mapper};

const ASC: Option<u64> = Some(0x3_9460_0000);
const SRAM: u64 = 0x3_946c_0000;

struct Mtp(Mapper);

impl Buffers for Mtp {
    fn give(&mut self, endpoint: u8, bytes: u64, at: Option<u64>) -> Option<u64> {
        self.0.give(endpoint, bytes, at)
    }

    fn named(&mut self, _: u8, bytes: u64, at: u64) -> Named {
        named(ASC, bytes, at)
    }
}

fn buffer(pages: u64, at: u64) -> u64 {
    1 << 52 | pages << 44 | at
}

fn oslog(bytes: u64, at: u64) -> u64 {
    1 << 56 | bytes << 36 | at >> 12
}

/// What a session that runs makes of one request, what it sent, and how
/// often memory was given.
fn ask(endpoint: u8, payload: u64) -> (Result<Event, SessionError>, usize, usize) {
    let (model, mut b) = (Model::new(16), Mapper::default());
    let mut s = booted(&model, &mut b);
    let mut mtp = Mtp(Mapper::default());
    model.to_ap.borrow_mut().push_back((payload, endpoint.into()));
    let got = s.poll(&mut mtp);
    (got, sent(&model).len(), mtp.0 .0.len())
}

#[test]
fn only_what_lies_whole_in_the_sram_is_its_own() {
    for (bytes, at) in [(1, SRAM), (0x10_0000, SRAM), (1, SRAM + 0xf_ffff), (0x4000, SRAM + 0x8000)]
    {
        assert_eq!(named(ASC, bytes, at), Named::Own, "{bytes:x} {at:x}");
        assert_eq!(named(Some(0x3_9461_0000), bytes, at), Named::Refused, "another ASC");
        assert_eq!(named(None, bytes, at), Named::Refused);
    }
    for (bytes, at) in [
        (0, SRAM),
        (1, SRAM - 1),
        (0x4000, SRAM - 0x1000),
        (1, SRAM + 0x10_0000),
        (0x10_0001, SRAM),
        (2, SRAM + 0xf_ffff),
        (u64::MAX, SRAM),
        (0x4000, 0x100_0000),
    ] {
        assert_eq!(named(ASC, bytes, at), Named::Refused, "{bytes:x} {at:x}");
    }
}

#[test]
fn one_in_the_sram_is_neither_answered_nor_mapped() {
    assert_eq!(ask(ep::SYSLOG, buffer(4, SRAM)), (Ok(Event::Handled), 0, 0));
    assert_eq!(ask(ep::OSLOG, oslog(0x4000, SRAM)), (Ok(Event::Handled), 0, 0));
}

#[test]
fn one_elsewhere_ends_the_session_and_one_without_an_address_is_given() {
    for (e, payload) in
        [(ep::SYSLOG, buffer(4, 0x100_0000)), (ep::OSLOG, oslog(0x4000, 0x100_0000))]
    {
        assert_eq!(ask(e, payload), (Err(SessionError::NoBuffer(e)), 0, 0));
    }
    assert_eq!(ask(ep::SYSLOG, buffer(4, 0)), (Ok(Event::Handled), 1, 1));
    assert_eq!(ask(ep::OSLOG, oslog(0x4000, 0)), (Ok(Event::Handled), 1, 1));
    let past = SRAM + 0xf_f000;
    assert_eq!(ask(ep::SYSLOG, buffer(1, past)).0, Ok(Event::Handled));
    assert!(ask(ep::SYSLOG, buffer(2, past)).0.is_err(), "its length counts in pages");
}

#[test]
fn it_counts_as_given_so_the_next_is_refused_and_a_crash_is_one() {
    for (e, payload, end) in [
        (ep::CRASHLOG, buffer(4, SRAM), SessionError::Crashed),
        (ep::SYSLOG, buffer(4, SRAM), SessionError::BadBuffer(ep::SYSLOG)),
        (ep::OSLOG, oslog(0x4000, SRAM), SessionError::BadBuffer(ep::OSLOG)),
    ] {
        let (model, mut b) = (Model::new(16), Mapper::default());
        let mut s = booted(&model, &mut b);
        let mut mtp = Mtp(Mapper::default());
        model.to_ap.borrow_mut().extend([(payload, e.into()); 2]);
        assert_eq!(s.poll(&mut mtp), Ok(Event::Handled));
        assert_eq!(s.poll(&mut mtp), Err(end));
    }
}
