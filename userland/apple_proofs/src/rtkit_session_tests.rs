// NONOS Operating System (AGPL-3.0-or-later)
//! One coprocessor session against the mailbox model: woken with IOP power
//! INIT, booted in the order of Linux, its buffer requests answered with memory
//! the caller maps and each endpoint given once, an I/O report echoed, a
//! syslog entry acknowledged only on the next poll, messages held while the
//! FIFO is full and posted in order, application messages handed up only
//! once it runs, and a crash log message after its buffer a crash.

use crate::apple::rtkit::{ep, power, Message};
use crate::apple::rtkit_session::{Buffers, Event, Session, SessionError};
use crate::asc_mailbox_tests::Model;

fn mgmt(kind: u64, low: u64) -> (u64, u64) {
    ((kind << 52) | low, 0)
}

pub fn sent(m: &Model) -> Vec<(u64, u64)> {
    m.to_iop.borrow_mut().drain(..).collect()
}

/// Gives each request the next 16 KiB-aligned address, or what it chose.
#[derive(Default)]
pub struct Mapper(pub Vec<(u8, u64, Option<u64>)>);

impl Buffers for Mapper {
    fn give(&mut self, endpoint: u8, bytes: u64, at: Option<u64>) -> Option<u64> {
        self.0.push((endpoint, bytes, at));
        Some(at.unwrap_or(0x10_0000 * self.0.len() as u64))
    }
}

/// Wake, HELLO 11..12, one map page of crash log, syslog, I/O report and
/// 0x20, IOP and AP power ON: a running session.
pub fn booted<'a>(model: &'a Model, b: &mut Mapper) -> Session<&'a Model> {
    let mut s = Session::wake(model);
    assert_eq!(sent(model), [((6 << 52) | u64::from(power::INIT), 0)]);
    let map = (1 << 51) | (1 << ep::CRASHLOG) | (1 << ep::SYSLOG) | (1 << ep::IOREPORT);
    for w in [mgmt(1, (12 << 16) | 11), mgmt(8, map | (1 << 32) | 1), mgmt(7, 0x20)] {
        model.to_ap.borrow_mut().push_back(w);
        assert_eq!(s.poll(b), Ok(Event::Handled));
    }
    let _ = sent(model);
    model.to_ap.borrow_mut().push_back(mgmt(0xb, 0x20));
    assert_eq!(s.poll(b), Ok(Event::Handled));
    assert!(s.running());
    s
}

#[test]
fn a_session_boots_and_hands_up_only_its_drivers_messages() {
    let (model, mut b) = (Model::new(16), Mapper::default());
    let mut s = Session::wake(&model);
    model.to_ap.borrow_mut().push_back((0x55, 0x20));
    let early = Message { endpoint: 0x20, payload: 0x55 };
    assert_eq!(s.poll(&mut b), Err(SessionError::Early(early)));
    assert_eq!(s.poll(&mut b), Err(SessionError::Stopped), "a stopped session stays stopped");
    let _ = sent(&model);
    let mut s = booted(&model, &mut b);
    assert_eq!(s.poll(&mut b), Ok(Event::Idle));
    model.to_ap.borrow_mut().push_back((0x55, 0x20));
    assert_eq!(s.poll(&mut b), Ok(Event::App(early)));
    s.send_app(Message { endpoint: 0x21, payload: 9 }).unwrap();
    assert_eq!(
        s.send_app(Message { endpoint: ep::SYSLOG, payload: 9 }),
        Err(SessionError::Stopped)
    );
    assert_eq!(sent(&model), [(9, 0x21)]);
}

#[test]
fn each_buffer_is_given_once_and_a_crash_log_after_its_buffer_is_a_crash() {
    let (model, mut b) = (Model::new(16), Mapper::default());
    let mut s = booted(&model, &mut b);
    let req = |pages: u64, iova: u64| (1 << 52) | (pages << 44) | iova;
    model.to_ap.borrow_mut().push_back((req(4, 0), u64::from(ep::SYSLOG)));
    model.to_ap.borrow_mut().push_back((req(2, 0x7000_0000), u64::from(ep::IOREPORT)));
    assert_eq!((s.poll(&mut b), s.poll(&mut b)), (Ok(Event::Handled), Ok(Event::Handled)));
    assert_eq!(b.0, [(ep::SYSLOG, 0x4000, None), (ep::IOREPORT, 0x2000, Some(0x7000_0000))]);
    let replies = sent(&model);
    assert_eq!(replies[0], (req(4, 0x10_0000), u64::from(ep::SYSLOG)));
    assert_eq!(replies[1], (req(2, 0x7000_0000), u64::from(ep::IOREPORT)));
    model.to_ap.borrow_mut().push_back((req(4, 0), u64::from(ep::SYSLOG)));
    assert_eq!(s.poll(&mut b), Err(SessionError::BadBuffer(ep::SYSLOG)));
    let mut s = booted(&model, &mut b);
    for _ in 0..2 {
        model.to_ap.borrow_mut().push_back((req(1, 0), u64::from(ep::CRASHLOG)));
    }
    assert_eq!(s.poll(&mut b), Ok(Event::Handled));
    assert_eq!(s.poll(&mut b), Err(SessionError::Crashed));
}

#[test]
fn an_io_report_is_echoed_and_a_syslog_entry_acknowledged_on_the_next_poll() {
    let (model, mut b) = (Model::new(16), Mapper::default());
    let mut s = booted(&model, &mut b);
    let echo = (0x8 << 52) | 0x1234;
    model.to_ap.borrow_mut().push_back((echo, u64::from(ep::IOREPORT)));
    assert_eq!(s.poll(&mut b), Ok(Event::Handled));
    assert_eq!(sent(&model), [(echo, u64::from(ep::IOREPORT))]);
    model.to_ap.borrow_mut().push_back(((5 << 52) | 3, u64::from(ep::SYSLOG)));
    assert_eq!(s.poll(&mut b), Ok(Event::Syslog { index: 3 }));
    assert!(sent(&model).is_empty(), "not acknowledged while the caller reads it");
    assert_eq!(s.poll(&mut b), Ok(Event::Idle));
    assert_eq!(sent(&model), [((5 << 52) | 3, u64::from(ep::SYSLOG))]);
}

#[test]
fn messages_are_held_while_the_fifo_is_full_and_posted_in_order() {
    let (model, mut b) = (Model::new(1), Mapper::default());
    let mut s = booted(&model, &mut b);
    // What the boot left held goes out one message a poll.
    while !sent(&model).is_empty() {
        assert_eq!(s.poll(&mut b), Ok(Event::Idle));
    }
    for p in 0..3 {
        s.send_app(Message { endpoint: 0x20, payload: p }).unwrap();
    }
    for p in 0..3 {
        assert_eq!(sent(&model), [(p, 0x20)]);
        assert_eq!(s.poll(&mut b), Ok(Event::Idle));
    }
    // One in the FIFO and sixteen held.
    for p in 0..17 {
        s.send_app(Message { endpoint: 0x20, payload: p }).unwrap();
    }
    assert_eq!(s.send_app(Message { endpoint: 0x20, payload: 0 }), Err(SessionError::Stalled));
}

#[test]
fn only_rtkits_own_endpoints_reach_the_buffer_service() {
    use crate::apple::rtkit_system::system;
    for endpoint in 0..=u8::MAX {
        let m = Message { endpoint, payload: 1 << 52 };
        assert_eq!(system(m).is_some(), (1..0x20).contains(&endpoint), "endpoint {endpoint:#x}");
    }
    let (model, mut b) = (Model::new(16), Mapper::default());
    let mut s = booted(&model, &mut b);
    model.to_ap.borrow_mut().push_back(((1 << 52) | (1 << 44), 0xff));
    let m = Message { endpoint: 0xff, payload: (1 << 52) | (1 << 44) };
    assert_eq!(
        s.poll(&mut b),
        Ok(Event::App(m)),
        "a buffer-shaped message to 0xff is the driver's"
    );
    assert!(b.0.is_empty());
}
