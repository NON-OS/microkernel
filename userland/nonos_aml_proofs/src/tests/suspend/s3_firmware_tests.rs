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

//! S3 when the firmware's own calls fail: a \_PTS that never ends is cut by
//! the budget and the sleep and the way back still run, \_WAK and \_TTS(0)
//! among them; a \_WAK that never ends is cut too and \_TTS(0) still runs;
//! and what \_WAK answers reads as no failure, a failure for want of power,
//! a failure for heat, or the method's own fault.

use super::logged::logged;
use super::model::Model;
use crate::enc::*;
use crate::object::Object;
use crate::rig::Rig;
use crate::suspend::{suspend_s3, waking, Outcome, Waking};

/// While (One) {}: a method that never ends.
fn forever() -> Vec<u8> {
    pkg(0xA2, &int(1))
}

fn machine(pts: &[u8], wak: Option<&[u8]>) -> Rig {
    let sx = |a: u64| package(4, &[int(a), int(a), int(0), int(0)]);
    let nop = |n: &str| method(n, 1, &[]);
    let wak = wak.map(|body| method("\\_WAK", 1, body)).unwrap_or_default();
    let all = cat(&[
        &name_obj("\\_S0", &sx(0)),
        &name_obj("\\_S3", &sx(5)),
        &nop("\\_TTS"),
        &method("\\_PTS", 1, pts),
        &wak,
        &device("\\_SI", &nop("_SST")),
    ]);
    Rig::new(&all).connected()
}

fn attempt(r: &mut Rig) -> (Outcome, Vec<String>) {
    let mut hw = Model::default();
    let log = hw.log.clone();
    let Rig { aml, probe } = r;
    let out = suspend_s3(aml, &mut logged(probe, log.clone()), &mut hw, &[], 0x9A000);
    let lines = log.borrow().clone();
    (out, lines)
}

fn after(log: &[String], first: &str, then: &str) -> bool {
    let at = |s: &str| log.iter().position(|l| l == s);
    matches!((at(first), at(then)), (Some(a), Some(b)) if a < b)
}

#[test]
fn a_pts_that_never_ends_is_cut_and_the_way_back_still_runs() {
    let wak = ret(&package(2, &[int(0), int(0)]));
    let (out, log) = attempt(&mut machine(&forever(), Some(&wak)));
    assert!(matches!(out.pts, Some(Err(_))), "_PTS cut short: {:?}", out.pts);
    assert!(out.entered, "the sleep went on");
    assert!(after(&log, "\\_PTS(3)", "\\_WAK(3)"), "{log:?}");
    assert!(after(&log, "\\_WAK(3)", "\\_TTS(0)"), "{log:?}");
    assert_eq!(waking(&out.wak), Waking::Fine);
}

#[test]
fn a_wak_that_never_ends_is_cut_and_tts_still_runs() {
    let (out, log) = attempt(&mut machine(&[], Some(&forever())));
    assert_eq!(out.pts, Some(Ok(())));
    assert_eq!(waking(&out.wak), Waking::Faulted);
    assert!(after(&log, "\\_WAK(3)", "\\_TTS(0)"), "{log:?}");
}

#[test]
fn what_wak_answers_reads_as_its_status_says() {
    let status = |s: u64| ret(&package(2, &[int(s), int(0)]));
    for (body, want) in [
        (Some(status(0)), Waking::Fine),
        (Some(status(1)), Waking::NoPower),
        (Some(status(2)), Waking::TooHot),
        (Some(status(3)), Waking::NoPower),
        (Some(ret(&int(0))), Waking::Fine),
        (Some(Vec::new()), Waking::Fine),
        (None, Waking::Absent),
    ] {
        let (out, _) = attempt(&mut machine(&[], body.as_deref()));
        assert_eq!(waking(&out.wak), want, "{body:?}");
    }
    assert_eq!(waking(&Some(Ok(Object::Integer(1)))), Waking::Fine, "an integer is ACPI 1.0's");
}
