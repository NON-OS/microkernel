// NONOS Operating System (AGPL-3.0-or-later)
//! A machine with several adapters: one driver for each kind, all on one
//! controller, and net.core choosing among them by its shipped sweep.

use std::cell::Cell;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use crate::cable::Cable;
use crate::driver::Driver;
use crate::kinds::kind;
use crate::world::fresh_port;
use crate::{device, iface, setup, state};

const STEP_MS: i64 = 10;
/// How often the loop of net.core looks for a better link (server/runner).
const PROBE_MS: i64 = 1_000;

type Drivers = Arc<Mutex<Vec<(&'static str, u32, Driver)>>>;

pub struct Desk {
    /// Port 1 on, each with a live router behind its adapter.
    pub ports: Vec<Cable>,
    drivers: Drivers,
    /// Calls for the link a pass gave up on, answered before its own.
    pub late: Cell<u32>,
    _alone: MutexGuard<'static, ()>,
}

impl Desk {
    /// Ports for an adapter of each of `names`, none of them in yet.
    pub fn new(names: &[&'static str]) -> Self {
        let alone = nonos_libc::serial();
        nonos_libc::reset_push();
        setup::bind_port(0);
        let ports: Vec<_> = names.iter().map(|n| (kind(n), Cable::default())).collect();
        ports.iter().for_each(|(_, c)| c.carrier(true));
        let mut running: Vec<(&'static str, u32, Driver)> = Vec::new();
        // The last first, so a driver meets the adapter of another before its own.
        for &name in names.iter().rev() {
            if running.iter().all(|(n, ..)| *n != name) {
                let port = fresh_port();
                nonos_libc::set_service(kind(name).service.as_bytes(), port, port);
                running.push((name, port, Driver::start(kind(name), ports.clone())));
            }
        }
        let drivers = Arc::new(Mutex::new(running));
        let called = drivers.clone();
        nonos_libc::set_responder(move |to, req| {
            let all = called.lock().unwrap_or_else(PoisonError::into_inner);
            let (.., driver) =
                all.iter().find(|d| u64::from(d.1) == to).expect("a call to no driver");
            driver.call(req)
        });
        let ports = ports.into_iter().map(|(_, c)| c).collect();
        Self { ports, drivers, late: Cell::new(0), _alone: alone }
    }

    fn step(&self) {
        nonos_libc::advance(STEP_MS);
        if nonos_libc::mk_uptime_ms() % PROBE_MS < STEP_MS {
            let all = self.drivers.lock().unwrap_or_else(PoisonError::into_inner);
            all.iter().for_each(|(.., d)| d.idle());
            drop(all);
            let port = setup::bound_port();
            for _ in 0..self.late.get() {
                let _ = device::link_up(port);
            }
            iface::relink::check();
            setup::reevaluate();
        }
        if setup::bound_port() != 0 {
            iface::poll::pump();
        }
    }

    /// Whether `f` holds within `ms` of the clock.
    pub fn within(&self, ms: i64, f: impl Fn(&Self) -> bool) -> bool {
        (0..ms / STEP_MS).any(|_| {
            self.step();
            f(self)
        })
    }

    /// The driver the stack is bound to, once it has a lease through it.
    pub fn leased(&self) -> Option<&'static str> {
        state::lease().filter(|l| l.bound)?;
        let all = self.drivers.lock().unwrap_or_else(PoisonError::into_inner);
        all.iter().find(|d| d.1 == setup::bound_port()).map(|d| d.0)
    }

    /// The leases the router behind port `at` gave.
    pub fn leases(&self, at: usize) -> u32 {
        self.ports[at].look().router.acks
    }
}

impl Drop for Desk {
    /// The responder owns the drivers too: letting it go ends their threads.
    fn drop(&mut self) {
        setup::bind_port(0);
        nonos_libc::set_responder(|_, _| Vec::new());
        nonos_libc::reset_push();
    }
}
