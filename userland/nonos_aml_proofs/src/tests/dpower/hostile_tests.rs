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

//! A device's _PS0, _PS3 and _PSC, and its power resource's _ON and _OFF,
//! made to loop, sleep for ever, fault or answer what is no state. A move
//! through one stops at the budget of one evaluation with a fault; the
//! device keeps the state it was in, every resource count stays true, and
//! once its firmware behaves again the same move works. One whose _OFF alone
//! fails is a failed move: the device stays recorded on, and its next move
//! runs every step. A _PSC that answers garbage gives no state, never a
//! wrong one, and a status read stops at the status budget.

use super::rig::say;
use crate::consts::at;
use crate::device_power::{psc, DState, DevicePower, MoveError, PowerPool};
use crate::enc::*;
use crate::exec::FaultKind;
use crate::object::Object;
use crate::probe::Probe;
use crate::run::boot;
use crate::tests::platform::run::evaluator;

const LOOPS: u64 = 1;
const SLEEPS: u64 = 2;
const FAULTS: u64 = 3;
const GARBAGE: u64 = 4;

/// What `mode` names makes the method do, before its own work.
fn hostile(mode: &str) -> Vec<u8> {
    let is = |k: u64| e(0x93, &[&name(mode), &int(k)]);
    let forever = pkg(0xA2, &cat(&[&int(1), &[0xA3]]));
    let sleeps = pkg(0xA2, &cat(&[&int(1), &e(0x5B22, &[&int(1000)])]));
    let divide = e(0x78, &[&int(1), &name("\\ZRO"), &[0], &[0]]);
    cat(&[
        &if_(&is(LOOPS), &forever),
        &if_(&is(SLEEPS), &sleeps),
        &if_(&is(FAULTS), &divide),
        &if_(&is(GARBAGE), &ret(&string("garbage"))),
    ])
}

fn src() -> Vec<u8> {
    let ps0 = cat(&[&hostile("\\MPS0"), &say(0x40), &store(&int(0), &name("\\DST"))]);
    let ps3 = cat(&[&hostile("\\MPS3"), &say(0x43), &store(&int(3), &name("\\DST"))]);
    let pscs = cat(&[&hostile("\\MPSC"), &ret(&name("\\DST"))]);
    let on = cat(&[&hostile("\\MON_"), &say(0xA1)]);
    let off = cat(&[&hostile("\\MOFF"), &say(0xA0)]);
    let set = |m: &str| method(&format!("\\S{}", &m[2..]), 1, &store(&arg(0), &name(m)));
    let modes = ["\\MPS0", "\\MPS3", "\\MPSC", "\\MON_", "\\MOFF"];
    let mut parts: Vec<Vec<u8>> = modes.iter().map(|m| name_obj(m, &int(0))).collect();
    parts.extend(modes.iter().map(|m| set(m)));
    parts.push(method("\\SDST", 1, &store(&arg(0), &name("\\DST"))));
    parts.push(name_obj("\\ZRO", &int(0)));
    parts.push(name_obj("\\DST", &int(3)));
    parts.push(power_res(
        "\\PRH",
        0,
        0,
        &cat(&[&method("_ON_", 0, &on), &method("_OFF", 0, &off)]),
    ));
    parts.push(device(
        "\\_SB.HDEV",
        &cat(&[
            &name_obj("_PR0", &package(1, &[name("\\PRH")])),
            &method("_PS0", 0, &ps0),
            &method("_PS3", 0, &ps3),
            &method("_PSC", 0, &pscs),
        ]),
    ));
    parts.concat()
}

struct Rig {
    aml: crate::load::Aml,
    probe: Probe,
    dp: DevicePower,
    pool: PowerPool,
    dev: u32,
    res: u32,
}

impl Rig {
    fn new() -> Rig {
        let (aml, _) = boot(&src(), 2);
        let (dev, res) = (at(&aml, "\\_SB.HDEV").unwrap(), at(&aml, "\\PRH").unwrap());
        Rig {
            aml,
            probe: Probe::default(),
            dp: DevicePower::default(),
            pool: PowerPool::default(),
            dev,
            res,
        }
    }

    /// Sets `which` (\\MPS0, \\MPS3, \\MPSC, \\MON_, \\MOFF or \\DST) to `k`.
    fn mode(&mut self, which: &str, k: u64) {
        let name = if which == "\\DST" { "\\SDST".into() } else { format!("\\S{}", &which[2..]) };
        let setter = at(&self.aml, &name).unwrap();
        evaluator(&mut self.probe)(&mut self.aml, setter, vec![Object::Integer(k)]).unwrap();
    }

    fn set(&mut self, from: DState, to: DState) -> Result<(), MoveError> {
        let Rig { aml, probe, dp, pool, dev, .. } = self;
        dp.set(pool, aml, &mut evaluator(probe), *dev, from, to)
    }

    fn psc(&mut self) -> Option<DState> {
        psc(&mut self.aml, &mut evaluator(&mut self.probe), self.dev)
    }
}

fn kind(r: Result<(), MoveError>) -> Option<FaultKind> {
    match r {
        Err(MoveError::Fault(f)) => Some(f.kind),
        _ => None,
    }
}

#[test]
fn a_ps0_that_will_not_end_leaves_the_device_off_and_nothing_held() {
    let kinds =
        [(LOOPS, FaultKind::Steps), (SLEEPS, FaultKind::Time), (FAULTS, FaultKind::DivideByZero)];
    for (k, want) in kinds {
        let mut r = Rig::new();
        r.mode("\\MPS0", k);
        assert_eq!(kind(r.set(DState::D3Cold, DState::D0)), Some(want), "{k}");
        assert_eq!((r.pool.holders(r.res), r.dp.state(r.dev)), (0, None), "{k}: nothing held");
        assert_eq!(r.psc(), Some(DState::D3Hot), "{k}: plainly still off");
        r.mode("\\MPS0", 0);
        assert!(r.set(DState::D3Cold, DState::D0).is_ok(), "{k}: behaving again, it moves");
        assert_eq!((r.pool.holders(r.res), r.dp.state(r.dev)), (1, Some(DState::D0)));
    }
}

#[test]
fn a_ps3_that_will_not_end_leaves_the_device_on_and_usable() {
    for k in [LOOPS, SLEEPS, FAULTS] {
        let mut r = Rig::new();
        r.set(DState::D3Cold, DState::D0).unwrap();
        r.mode("\\MPS3", k);
        assert!(kind(r.set(DState::D0, DState::D3Cold)).is_some(), "{k}: refused");
        assert_eq!(r.dp.state(r.dev), Some(DState::D0), "{k}: still on as recorded");
        assert_eq!(r.pool.holders(r.res), 1, "{k}: its resource still on under it");
        assert_eq!(r.psc(), Some(DState::D0), "{k}: and by its own word");
        r.mode("\\MPS3", 0);
        assert!(r.set(DState::D0, DState::D3Cold).is_ok(), "{k}");
        assert_eq!((r.pool.holders(r.res), r.dp.state(r.dev)), (0, Some(DState::D3Cold)));
    }
}

#[test]
fn a_resource_on_that_will_not_end_refuses_the_move_and_holds_nothing() {
    for k in [LOOPS, SLEEPS, FAULTS] {
        let mut r = Rig::new();
        r.mode("\\MON_", k);
        assert!(kind(r.set(DState::D3Cold, DState::D0)).is_some(), "{k}");
        assert_eq!((r.pool.holders(r.res), r.dp.state(r.dev)), (0, None), "{k}");
        assert_eq!(r.psc(), Some(DState::D3Hot), "{k}: _PS0 never ran");
    }
}

#[test]
fn a_resource_off_that_will_not_end_fails_the_move_and_keeps_the_device_on() {
    for k in [LOOPS, SLEEPS, FAULTS] {
        let mut r = Rig::new();
        r.set(DState::D3Cold, DState::D0).unwrap();
        r.mode("\\MOFF", k);
        assert!(kind(r.set(DState::D0, DState::D3Cold)).is_some(), "{k}: the move failed");
        assert_eq!(r.dp.state(r.dev), Some(DState::D0), "{k}: no state claimed it did not reach");
        assert_eq!(r.pool.holders(r.res), 1, "{k}: still on, still held by the device");
        r.mode("\\MOFF", 0);
        let before = r.probe.debug.len();
        assert!(r.set(DState::D0, DState::D0).is_ok(), "{k}: back to D0");
        let ran = &r.probe.debug[before..];
        assert!(ran.contains(&"Integer(64)".to_string()), "{k}: its _PS0 run again: {ran:?}");
        assert_eq!((r.dp.state(r.dev), r.pool.holders(r.res)), (Some(DState::D0), 1), "{k}");
        assert!(r.set(DState::D0, DState::D3Cold).is_ok(), "{k}: off once _OFF behaves");
        assert_eq!((r.dp.state(r.dev), r.pool.holders(r.res)), (Some(DState::D3Cold), 0), "{k}");
        assert!(r.set(DState::D3Cold, DState::D0).is_ok(), "{k}: on again, _ON run afresh");
        assert_eq!(r.pool.holders(r.res), 1, "{k}");
    }
}

/// A status read stops at the status budget: a looping _STA or _PSC after a
/// tenth of a million steps, a sleeping one after 1.5 s of sleep asked.
#[test]
fn a_status_read_that_will_not_end_stops_at_the_status_budget() {
    use crate::exec::{ExecLimits, Machine};
    let mut r = Rig::new();
    for (k, want) in [(LOOPS, FaultKind::Steps), (SLEEPS, FaultKind::Time)] {
        r.mode("\\MPSC", k);
        let psc = at(&r.aml, "\\_SB.HDEV._PSC").unwrap();
        let mut probe = Probe::default();
        let lim = ExecLimits::for_method(*b"_PSC");
        let mut m = Machine::new(&mut r.aml, &mut probe, lim);
        let got = m.evaluate(&mut r.aml, psc, vec![]).unwrap_err().kind;
        assert!(m.steps() <= ExecLimits::STATUS.steps + 1, "{k}: {} steps", m.steps());
        assert_eq!(got, want, "{k}");
    }
}

#[test]
fn a_return_value_where_none_is_read_changes_nothing() {
    let mut r = Rig::new();
    for m in ["\\MPS0", "\\MPS3", "\\MON_", "\\MOFF"] {
        r.mode(m, GARBAGE);
    }
    assert!(r.set(DState::D3Cold, DState::D0).is_ok());
    assert!(r.set(DState::D0, DState::D3Cold).is_ok());
    assert_eq!(r.pool.holders(r.res), 0);
}

#[test]
fn a_psc_that_answers_no_state_gives_none() {
    let mut r = Rig::new();
    for k in [LOOPS, SLEEPS, FAULTS, GARBAGE] {
        r.mode("\\MPSC", k);
        assert_eq!(r.psc(), None, "{k}: no state, never a wrong one");
    }
    for (v, want) in [(4u64, None), (u64::MAX, None), (2, Some(DState::D2))] {
        r.mode("\\MPSC", 0);
        r.mode("\\DST", v);
        assert_eq!(r.psc(), want, "{v}: past D3 is no state");
    }
}
