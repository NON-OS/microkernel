// NONOS Operating System (AGPL-3.0-or-later)
//! Starting several application endpoints of one coprocessor.

use crate::apple::rtkit_session::Session;
use crate::apple::smc_sram::SramBuffers;
use crate::asc_mailbox_tests::Model;

fn mgmt(kind: u64, low: u64) -> (u64, u64) {
    ((kind << 52) | low, 0)
}

#[test]
fn each_of_several_endpoints_is_started_and_once() {
    let model = Model::new(16);
    let mut s = Session::wake(&model);
    let map = (1 << 51) | (1 << 32) | 0b11;
    model.to_ap.borrow_mut().extend([mgmt(1, (12 << 16) | 11), mgmt(8, map), mgmt(7, 0x20)]);
    model.to_ap.borrow_mut().push_back(mgmt(0xb, 0x20));
    while !s.running() {
        s.poll(&mut SramBuffers::default()).unwrap();
    }
    model.to_iop.borrow_mut().clear();
    for endpoint in [0x20, 0x21, 0x21, 0x20] {
        s.start_app(endpoint).unwrap();
    }
    let started = [0x20, 0x21].map(|endpoint: u64| mgmt(5, endpoint << 32 | 2));
    assert_eq!(*model.to_iop.borrow(), started);
}
