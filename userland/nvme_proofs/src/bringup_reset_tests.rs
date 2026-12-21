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

//! The reset of a controller firmware left mid-enable: the driver waits out
//! the enable before it clears CC.EN, in bounded time, ending on RDY or CFS.

use crate::admin::{
    await_ready_before_disable, disable_start, pre_disable_step, DisableStart, PreDisableStep,
};
use crate::constants::{CC_EN, CSTS_CFS, CSTS_RDY};
use crate::error::NvmeError;
use core::cell::Cell;

#[test]
fn the_reset_waits_out_an_enable_firmware_left_half_done() {
    // CC.EN set, RDY and CFS clear: mid-enable, wait before clearing EN.
    assert_eq!(disable_start(CC_EN, 0), DisableStart::AwaitReady);
    // RDY already up, or a fatal controller: clear at once.
    assert_eq!(disable_start(CC_EN, CSTS_RDY), DisableStart::Clear);
    assert_eq!(disable_start(CC_EN, CSTS_CFS), DisableStart::Clear);
    // Disabled already (a RDY still set is finishing a disable): clear.
    assert_eq!(disable_start(0, 0), DisableStart::Clear);
    assert_eq!(disable_start(0, CSTS_RDY), DisableStart::Clear);
    // Gone from the bus, whatever CC read.
    assert_eq!(disable_start(CC_EN, u32::MAX), DisableStart::Gone);
    assert_eq!(disable_start(u32::MAX, u32::MAX), DisableStart::Gone);

    let cap = 20u64 << 24; // CAP.TO 20: 10 s
    assert!(matches!(pre_disable_step(cap, 0, 0), Ok(PreDisableStep::Wait)));
    assert!(matches!(pre_disable_step(cap, 0, 9_999), Ok(PreDisableStep::Wait)));
    assert!(matches!(pre_disable_step(cap, 0, 10_000), Ok(PreDisableStep::Clear)), "reset anyway");
    assert!(matches!(pre_disable_step(cap, CSTS_RDY, 3), Ok(PreDisableStep::Clear)));
    assert!(matches!(pre_disable_step(cap, CSTS_CFS, 3), Ok(PreDisableStep::Clear)));
    assert!(matches!(pre_disable_step(cap, u32::MAX, 0), Err(NvmeError::UnsupportedController)));
}

/// Run the pre-disable wait against CSTS `csts(ms)` on a clock that moves
/// `tick` each read and fails from read `fail_at` on.
fn pre_disable(
    cap: u64,
    tick: u64,
    fail_at: u64,
    csts: impl Fn(u64) -> u32,
) -> (Result<(), NvmeError>, u64) {
    let now = Cell::new(0u64);
    let reads = Cell::new(0u64);
    let r = await_ready_before_disable(
        cap,
        || csts(now.get()),
        || {
            reads.set(reads.get() + 1);
            assert!(reads.get() < 10_000_000, "the wait did not end");
            if reads.get() >= fail_at {
                return None;
            }
            let t = now.get();
            now.set(t + tick);
            Some(t)
        },
    );
    (r, now.get())
}

#[test]
fn the_pre_disable_wait_is_bounded_and_ends_on_rdy_or_cfs() {
    let cap = 20u64 << 24;
    let (r, at) = pre_disable(cap, 1, u64::MAX, |ms| if ms >= 700 { CSTS_RDY } else { 0 });
    assert!(r.is_ok() && (700..=702).contains(&at));
    let (r, at) = pre_disable(cap, 1, u64::MAX, |ms| if ms >= 50 { CSTS_CFS } else { 0 });
    assert!(r.is_ok() && at <= 52);
    // RDY never comes: the reset goes ahead once CAP.TO has passed.
    let (r, at) = pre_disable(cap, 3, u64::MAX, |_| 0);
    assert!(r.is_ok() && (10_000..=10_006).contains(&at), "{at}");
    let (r, _) = pre_disable(cap, 1, u64::MAX, |_| u32::MAX);
    assert!(matches!(r, Err(NvmeError::UnsupportedController)));
    // A clock that fails ends the wait, at the first read or midway.
    for fail_at in [1u64, 2, 500] {
        let (r, _) = pre_disable(cap, 1, fail_at, |_| 0);
        assert!(matches!(r, Err(NvmeError::ClockFailed)), "clock lost at read {fail_at}");
    }
}
