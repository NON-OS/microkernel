// NONOS Operating System (AGPL-3.0-or-later)
//! Waking the SMC and asking where its shared buffer lies: an RTKit buffer
//! the SMC names in its SRAM is answered with that address and kept for
//! the log, one with no address (a request for RAM) refused; endpoint 0x20
//! is started only once running, only if announced, and once; INITIALIZE
//! goes after it, and its answer is the address of the buffer; a silent SMC
//! ends at the deadline.

use crate::apple::rtkit::ep;
use crate::apple::rtkit_session::{Session, SessionError};
use crate::apple::smc::{Smc, ENDPOINT};
use crate::apple::smc_probe::{probe, ProbeError};
use crate::apple::smc_sram::{Named, SramBuffers};
use crate::asc_mailbox_tests::Model;

fn mgmt(kind: u64, low: u64) -> (u64, u64) {
    ((kind << 52) | low, 0)
}

fn req(pages: u64, iova: u64) -> u64 {
    (1 << 52) | (pages << 44) | iova
}

/// HELLO 11..12, a map page from 0x20 (0x20, 0x21, 0x22, 0x24), then
/// IOP and AP power ON, with a crash log buffer named in SRAM between.
fn boot(model: &Model) {
    let map = (1 << 51) | (1 << ep::CRASHLOG) | (1 << ep::SYSLOG) | (1 << ep::IOREPORT);
    let mut q = model.to_ap.borrow_mut();
    q.push_back(mgmt(1, (12 << 16) | 11));
    q.push_back(mgmt(8, map | (1 << 32) | 1));
    q.push_back((req(1, 0x2_3fe0_8000), u64::from(ep::CRASHLOG)));
    q.push_back(mgmt(7, 0x20));
    q.push_back(mgmt(0xb, 0x20));
}

#[test]
fn the_smc_names_its_shared_buffer() {
    let model = Model::new(16);
    boot(&model);
    model.to_ap.borrow_mut().push_back((0x2_3fe0_4000, u64::from(ENDPOINT)));
    let p = probe(&model, || false).expect("probed");
    assert_eq!(p.shmem, 0x2_3fe0_4000);
    assert_eq!(p.buffers.count, 1);
    assert_eq!(
        p.buffers.named[0],
        Named { endpoint: ep::CRASHLOG, bytes: 0x1000, at: 0x2_3fe0_8000 }
    );
    let sent: Vec<_> = model.to_iop.borrow().iter().copied().collect();
    let start = sent
        .iter()
        .position(|&m| m == mgmt(5, (u64::from(ENDPOINT) << 32) | 2))
        .expect("0x20 started");
    let init =
        sent.iter().position(|&m| m == (Smc::initialize(), u64::from(ENDPOINT))).expect("asked");
    assert!(start < init, "the endpoint is started before INITIALIZE");
    assert!(
        sent.contains(&(req(1, 0x2_3fe0_8000), u64::from(ep::CRASHLOG))),
        "answered with its own address"
    );
}

#[test]
fn a_request_for_ram_is_refused() {
    let model = Model::new(16);
    boot(&model);
    model.to_ap.borrow_mut().push_back((req(4, 0), u64::from(ep::SYSLOG)));
    let r = probe(&model, || false).err();
    assert_eq!(r, Some(ProbeError::Session(SessionError::NoBuffer(ep::SYSLOG))));
    assert_eq!(SramBuffers::default().named[0], Named::default());
}

#[test]
fn a_silent_smc_ends_at_the_deadline() {
    let model = Model::new(16);
    boot(&model);
    assert_eq!(probe(&model, || false).err(), Some(ProbeError::Timeout));
    assert_eq!(probe(&Model::new(16), || true).err(), Some(ProbeError::Timeout));
}

#[test]
fn only_an_announced_application_endpoint_starts_and_once() {
    let model = Model::new(16);
    let mut s = Session::wake(&model);
    assert_eq!(s.start_app(ENDPOINT), Err(SessionError::Stopped), "not before it runs");
    boot(&model);
    let mut b = SramBuffers::default();
    while !s.running() {
        s.poll(&mut b).unwrap();
    }
    model.to_iop.borrow_mut().clear();
    assert_eq!(s.start_app(0x3f), Err(SessionError::Unannounced(0x3f)));
    assert_eq!(s.start_app(ep::SYSLOG), Err(SessionError::Unannounced(ep::SYSLOG)));
    s.start_app(ENDPOINT).unwrap();
    s.start_app(ENDPOINT).unwrap();
    assert_eq!(model.to_iop.borrow().len(), 1, "started once");
}

#[test]
fn another_endpoint_does_not_name_the_buffer_and_the_deadline_is_asked_each_time() {
    let model = Model::new(16);
    boot(&model);
    model.to_ap.borrow_mut().push_back((0x2_3fe0_0000, 0x21));
    model.to_ap.borrow_mut().push_back((0x2_3fe0_4000, u64::from(ENDPOINT)));
    assert_eq!(probe(&model, || false).expect("probed").shmem, 0x2_3fe0_4000);
    let asked = std::cell::Cell::new(0);
    let late = || {
        asked.set(asked.get() + 1);
        asked.get() > 3
    };
    assert_eq!(probe(&Model::new(16), late).err(), Some(ProbeError::Timeout));
    assert_eq!(asked.get(), 4, "no poll past the deadline");
}
