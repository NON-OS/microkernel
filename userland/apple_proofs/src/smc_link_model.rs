// NONOS Operating System (AGPL-3.0-or-later)
//! A whole SMC behind its mailbox: the RTKit handshake (asc_mailbox_tests'
//! FIFOs) and the keys (smc_model.rs) behind endpoint 0x20, answered each
//! time the kernel has stepped.

use crate::apple::rtkit::ep;
use crate::apple::smc::{Smc, ENDPOINT};
use crate::apple::smc_link::{Link, LinkError, Told};
use crate::apple::smc_own_memory::OwnMemory;
use crate::asc_mailbox_tests::Model as Fifos;
use crate::smc_model::Model;
use std::cell::RefCell;

pub const RAM: (u64, u64) = (0x100_0000_0000, 0x4_0000_0000);
pub const SHMEM: u64 = 0x2_3fe0_4000;
/// Between two steps, as init's loop waits.
pub const PASS: u64 = 20_000_000;

pub fn mgmt(kind: u64, low: u64) -> (u64, u64) {
    ((kind << 52) | low, 0)
}

pub fn request(pages: u64, iova: u64) -> (u64, u64) {
    ((1 << 52) | (pages << 44) | iova, u64::from(ep::CRASHLOG))
}

pub struct Machine {
    pub fifos: Fifos,
    pub smc: RefCell<Model>,
    /// INITIALIZE is answered with these, in order.
    pub initialized: RefCell<Vec<u64>>,
    /// Sent to endpoint 0x20, INITIALIZE too.
    pub asked: RefCell<Vec<u64>>,
}

impl Machine {
    pub fn laptop() -> Self {
        let m = Machine {
            fifos: Fifos::new(16),
            smc: RefCell::new(Model::laptop()),
            initialized: RefCell::new(vec![SHMEM]),
            asked: RefCell::default(),
        };
        let map = (1 << 51) | (1 << ep::CRASHLOG) | (1 << ep::SYSLOG);
        for w in [
            mgmt(1, (12 << 16) | 11),
            mgmt(8, map | (1 << 32) | 1),
            request(1, 0x2_3fe0_8000),
            mgmt(7, 0x20),
            mgmt(0xb, 0x20),
        ] {
            m.say(w);
        }
        m
    }

    pub fn say(&self, w: (u64, u64)) {
        self.fifos.to_ap.borrow_mut().push_back(w);
    }

    pub fn wake(&self) -> Link<&Fifos> {
        Link::wake(&self.fifos, OwnMemory::beside([RAM].into_iter()), 0)
    }

    /// Answer what came for endpoint 0x20.
    pub fn serve(&self) {
        let came: Vec<_> = self.fifos.to_iop.borrow_mut().drain(..).collect();
        for (msg, _) in came.into_iter().filter(|w| w.1 == u64::from(ENDPOINT)) {
            self.asked.borrow_mut().push(msg);
            if msg == Smc::initialize() {
                self.initialized
                    .take()
                    .into_iter()
                    .for_each(|w| self.say((w, u64::from(ENDPOINT))));
            } else {
                self.smc.borrow_mut().send(msg);
            }
        }
        for m in self.smc.borrow_mut().to_ap.drain(..) {
            self.say((m, u64::from(ENDPOINT)));
        }
    }
}

/// Every pass from `from` up to `to`, the SMC answering between them: what
/// each step told and when, up to an error.
pub fn run(
    link: &mut Link<&Fifos>,
    machine: &Machine,
    from: u64,
    to: u64,
) -> (Vec<(u64, Told)>, Option<LinkError>) {
    let (mut told, mut now) = (Vec::new(), from);
    while now < to {
        for _ in 0..4 {
            match link.step(now) {
                Ok(Told::Nothing) => break,
                Ok(t) => told.push((now, t)),
                Err(e) => return (told, Some(e)),
            }
        }
        machine.serve();
        now += PASS;
    }
    (told, None)
}
