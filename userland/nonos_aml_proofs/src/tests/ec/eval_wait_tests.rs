// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! The time an evaluation spends waiting on the embedded controller is its
//! own: a host that says each region access waited (`Host::waited_us`, the
//! capsule's EC handshake) has that waiting counted against the
//! evaluation's time budget with Sleep and Stall, so firmware polling a
//! slow EC in a loop is stopped at the budget, not at the step bound.

use crate::enc::*;
use crate::exec::{ExecLimits, Fault, FaultKind, Host, Machine, RegionAccess};
use crate::object::Object;
use crate::region::Space;
use crate::run::{boot, Probe};

/// The probe, with every region access taking `each_us` of waiting.
struct Slow {
    inner: Probe,
    each_us: u64,
    pending: u64,
    accesses: u64,
}

impl Host for Slow {
    fn sleep(&mut self, ms: u64) {
        self.inner.sleep(ms)
    }
    fn stall(&mut self, us: u64) {
        self.inner.stall(us)
    }
    fn timer(&mut self) -> u64 {
        self.inner.timer()
    }
    fn debug(&mut self, v: &Object) {
        self.inner.debug(v)
    }
    fn fatal(&mut self, kind: u8, code: u32, arg: u64) {
        self.inner.fatal(kind, code, arg)
    }
    fn region_read(&mut self, a: &RegionAccess<'_>) -> Option<u64> {
        (self.accesses, self.pending) = (self.accesses + 1, self.each_us);
        self.inner.region_read(a)
    }
    fn region_write(&mut self, a: &RegionAccess<'_>, v: u64) -> bool {
        (self.accesses, self.pending) = (self.accesses + 1, self.each_us);
        self.inner.region_write(a, v)
    }
    fn waited_us(&mut self) -> u64 {
        core::mem::take(&mut self.pending)
    }
    fn transaction(
        &mut self,
        a: &RegionAccess<'_>,
        access: [u8; 3],
        c: Option<&[u8]>,
        d: &mut Vec<u8>,
    ) -> bool {
        self.inner.transaction(a, access, c, d)
    }
    fn gpio(&mut self, c: &[u8], pin: u32, count: u32, w: Option<u64>) -> Option<u64> {
        self.inner.gpio(c, pin, count, w)
    }
    fn table(&mut self, s: &[u8], o: &[u8], t: &[u8]) -> Option<Vec<u8>> {
        self.inner.table(s, o, t)
    }
    fn admit_table(&mut self, b: &[u8]) -> bool {
        self.inner.admit_table(b)
    }
    fn lock_word(&mut self, old: u32, new: u32) -> Option<u32> {
        self.inner.lock_word(old, new)
    }
    fn lock_released(&mut self) {
        self.inner.lock_released()
    }
}

/// A status byte in the EC's space firmware polls until it reads 1, which it never does;
/// `before` runs first.
fn poller(before: &[u8]) -> Vec<u8> {
    let regs = cat(&[&region("\\ECST", 3, 0, 0x100), &field("\\ECST", 0x01, &[unit("STAT", 8)])]);
    let poll = pkg(0xA2, &e(0x93, &[&name("\\STAT"), &int(0)]));
    cat(&[&regs, &method("\\POLL", 0, &cat(&[before, &poll]))])
}

fn run(table: &[u8], each_us: u64) -> (Fault, u64) {
    let (mut aml, _) = boot(table, 2);
    let id = crate::consts::at(&aml, "\\POLL").unwrap();
    let mut host = Slow { inner: Probe::default(), each_us, pending: 0, accesses: 0 };
    Machine::new(&mut aml, &mut host, ExecLimits::DEFAULT).connect(&mut aml, Space(3));
    host.accesses = 0;
    let r = Machine::new(&mut aml, &mut host, ExecLimits::DEFAULT).evaluate(&mut aml, id, vec![]);
    (r.unwrap_err(), host.accesses)
}

#[test]
fn polling_a_slow_ec_stops_at_the_time_budget() {
    let budget_us = ExecLimits::DEFAULT.time_ms * 1000;
    for each_us in [499_000, 250_000, 1_000] {
        let (f, accesses) = run(&poller(&[]), each_us);
        assert_eq!(f.kind, FaultKind::Time, "{each_us} us an access");
        assert_eq!(accesses, budget_us / each_us + 1, "the access past the budget is the last");
    }
}

#[test]
fn an_ec_that_never_waits_leaves_the_loop_to_the_step_bound() {
    let (f, accesses) = run(&poller(&[]), 0);
    assert_eq!(f.kind, FaultKind::Steps);
    assert!(accesses > 1_000, "{accesses}");
}

#[test]
fn the_waiting_shares_the_budget_with_sleep() {
    let sleep = e(0x5B22, &[&int(9_800)]);
    let (f, accesses) = run(&poller(&sleep), 100_000);
    assert_eq!(f.kind, FaultKind::Time);
    assert_eq!(accesses, 3, "9.8 s slept, then 0.1 s an access: the third is past");
}
