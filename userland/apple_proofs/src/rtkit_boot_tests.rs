// NONOS Operating System (AGPL-3.0-or-later)
//! The boot of RTKit handshake against a coprocessor that answers as Linux
//! driver expects one to: the order of every message this side sends, the
//! endpoints it starts, when it calls the coprocessor running, and the
//! messages it refuses.

use crate::apple::rtkit::*;
use crate::apple::rtkit_boot::*;

fn hello(min: u64, max: u64) -> Mgmt {
    mgmt((1 << 52) | (max << 16) | min)
}

fn epmap(base: u64, bitmap: u64, last: bool) -> Mgmt {
    mgmt((8 << 52) | (base << 32) | bitmap | if last { 1 << 51 } else { 0 })
}

fn sent(out: Out) -> Vec<Message> {
    out.iter().collect()
}

#[test]
fn a_whole_boot_sends_each_message_in_linuxs_order() {
    let (mut b, wake) = Boot::wake();
    assert_eq!(wake, iop_power(power::INIT));
    assert_eq!(sent(b.step(hello(11, 12)).unwrap()), [hello_ack(12)]);
    // Page 0: management, crash log, syslog, I/O report and endpoint 0x20.
    let page0 = (1 << 0) | (1 << 1) | (1 << 2) | (1 << 4);
    assert_eq!(sent(b.step(epmap(0, page0, false)).unwrap()), [epmap_reply(0, false)]);
    let last = sent(b.step(epmap(1, 1, true)).unwrap());
    let starts = [ep::CRASHLOG, ep::SYSLOG, ep::IOREPORT].map(start_endpoint);
    assert_eq!(last, [[epmap_reply(1, true)].as_slice(), &starts].concat());
    assert_eq!(b.phase(), Phase::Power);
    assert!(b.endpoints.has(0x20) && !b.endpoints.has(ep::DEBUG));
    assert_eq!(sent(b.step(Mgmt::IopPower(power::ON)).unwrap()), [ap_power(power::ON)]);
    assert!(!b.running(), "not before the AP's own power reads ON");
    assert!(sent(b.step(Mgmt::ApPower(power::ON)).unwrap()).is_empty());
    assert!(b.running());
    assert_eq!(b.version, 12);
}

#[test]
fn iop_power_on_before_the_last_page_sends_ap_power_after_it() {
    let (mut b, _) = Boot::wake();
    b.step(hello(11, 11)).unwrap();
    assert!(sent(b.step(Mgmt::IopPower(power::ON)).unwrap()).is_empty());
    let out = sent(b.step(epmap(0, 1, true)).unwrap());
    assert_eq!(out, [epmap_reply(0, true), ap_power(power::ON)]);
    b.step(Mgmt::ApPower(power::ON)).unwrap();
    assert!(b.running());
}

#[test]
fn a_power_state_is_on_by_its_low_byte_only() {
    let (mut b, _) = Boot::wake();
    b.step(hello(12, 12)).unwrap();
    b.step(epmap(0, 1, true)).unwrap();
    assert!(sent(b.step(Mgmt::IopPower(power::SLEEP)).unwrap()).is_empty());
    assert!(sent(b.step(Mgmt::IopPower(power::IDLE)).unwrap()).is_empty(), "0x201 is not ON");
    // Linux compares the low byte alone, so 0x220 (INIT) reads as ON too.
    assert_eq!(sent(b.step(Mgmt::IopPower(power::INIT)).unwrap()), [ap_power(power::ON)]);
    b.step(Mgmt::ApPower(power::QUIESCED)).unwrap();
    assert!(!b.running());
    b.step(Mgmt::ApPower(power::ON)).unwrap();
    assert!(b.running());
}

#[test]
fn a_version_neither_speaks_or_a_message_out_of_turn_is_refused() {
    let (mut b, _) = Boot::wake();
    assert_eq!(b.step(hello(13, 14)), Err(Fault::Version { min: 13, max: 14 }));
    let (mut b, _) = Boot::wake();
    let early = epmap(0, 1, true);
    assert_eq!(b.step(early), Err(Fault::Unexpected(Phase::Hello, early)));
    b.step(hello(11, 12)).unwrap();
    let again = hello(11, 12);
    assert_eq!(b.step(again), Err(Fault::Unexpected(Phase::EpMap, again)));
    b.step(epmap(0, 1, true)).unwrap();
    let late = epmap(1, 1, true);
    assert_eq!(b.step(late), Err(Fault::Unexpected(Phase::Power, late)));
    assert_eq!(b.step(Mgmt::Other(3)), Err(Fault::Unexpected(Phase::Power, Mgmt::Other(3))));
}

#[test]
fn a_power_state_out_of_turn_never_makes_it_run() {
    let (mut b, _) = Boot::wake();
    // Both powers read ON before the map is whole: recorded, and no more.
    b.step(Mgmt::ApPower(power::ON)).unwrap();
    b.step(Mgmt::IopPower(power::ON)).unwrap();
    assert!(b.phase() == Phase::Hello && !b.running());
    b.step(hello(11, 12)).unwrap();
    let out = sent(b.step(epmap(0, 1, true)).unwrap());
    assert_eq!(out, [epmap_reply(0, true), ap_power(power::ON)]);
    assert!(!b.running(), "until AP power is answered");
    b.step(Mgmt::ApPower(power::ON)).unwrap();
    assert!(b.running());
    // Either one going down ends it, and both ON again is running again.
    for off in [Mgmt::IopPower(power::SLEEP), Mgmt::ApPower(power::QUIESCED)] {
        b.step(off).unwrap();
        assert!(!b.running(), "{off:?}");
        b.step(Mgmt::IopPower(power::ON)).unwrap();
        b.step(Mgmt::ApPower(power::ON)).unwrap();
        assert!(b.running());
    }
}

#[test]
fn an_answer_that_is_not_the_ap_power_asked_for_ends_nothing_and_is_kept() {
    let mut b = Boot::listen();
    b.step(Mgmt::Hello { min: 11, max: 12 }).unwrap();
    b.step(Mgmt::EpMap { base: 0, bitmap: 0, last: true }).unwrap();
    b.step(Mgmt::IopPower(0x120)).unwrap();
    for state in [0x220, 0x120, 0x21] {
        b.step(Mgmt::ApPower(state)).unwrap();
        assert!(!b.running(), "{state:#x}");
        assert_eq!((b.iop, b.ap), (0x120, state));
    }
    b.step(Mgmt::ApPower(power::ON)).unwrap();
    assert!(b.running());
}
