// NONOS Operating System (AGPL-3.0-or-later)
//! net.core over a running driver: its poll and its look at the link, a
//! step of the clock at a time.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::MutexGuard;

use crate::cable::Cable;
use crate::driver::Driver;
use crate::kinds::kind;
use crate::{device, iface, setup, state};

/// The clock between two turns of the loop of net.core.
const STEP_MS: i64 = 10;
/// The most one Ethernet frame carries over UDP and IPv4.
pub const FULL: usize = 1472;
/// A port no proof before this one used: net.core keeps what it learned.
static NEXT_PORT: AtomicU32 = AtomicU32::new(0x5000);

pub fn fresh_port() -> u32 {
    NEXT_PORT.fetch_add(1, Ordering::SeqCst)
}

pub struct World {
    pub cable: Cable,
    pub port: u32,
    pub mac: [u8; 6],
    _alone: MutexGuard<'static, ()>,
}

impl World {
    /// The driver of `name` running, with nothing in its port.
    pub fn new(name: &str) -> Self {
        Self::start(name, Cable::default())
    }

    /// The driver of `name` started on a port as `cable` has it.
    pub fn start(name: &str, cable: Cable) -> Self {
        let alone = nonos_libc::serial();
        let port = fresh_port();
        let driver = Driver::start(kind(name), vec![(kind(name), cable.clone())]);
        nonos_libc::set_responder(move |to, req| {
            assert_eq!(to, u64::from(port), "a call to another driver");
            driver.call(req)
        });
        setup::bind_port(0);
        Self { cable, port, mac: [0; 6], _alone: alone }
    }

    /// Plugged into a live router, net.core bound to it as its setup binds
    /// the first port whose link answers up.
    pub fn up(name: &str) -> Self {
        let mut w = Self::new(name);
        w.cable.carrier(true);
        w.cable.plug();
        w.bind();
        w
    }

    pub fn bind(&mut self) {
        assert!(self.within(20_000, |w| device::link_up(w.port) == Some(true)), "no link");
        self.mac = device::mac(self.port).expect("a station address");
        state::store(iface::build::build(self.mac, self.port).expect("an interface"));
        setup::bind_port(self.port);
    }

    fn step(&self) {
        nonos_libc::advance(STEP_MS);
        // Until a port is bound the stack has no link, only that of the last proof.
        if setup::bound_port() == 0 {
            return;
        }
        iface::relink::check();
        iface::poll::pump();
    }

    /// Whether `f` holds within `ms` of the clock.
    pub fn within(&self, ms: i64, f: impl Fn(&Self) -> bool) -> bool {
        (0..ms / STEP_MS).any(|_| {
            self.step();
            f(self)
        })
    }

    pub fn leased(&self) -> Option<[u8; 4]> {
        state::lease().filter(|l| l.bound).map(|l| l.ip)
    }
}

impl Drop for World {
    /// The responder owns the driver: letting it go ends its thread.
    fn drop(&mut self) {
        setup::bind_port(0);
        nonos_libc::set_responder(|_, _| Vec::new());
    }
}
