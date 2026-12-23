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
//! The power button left to the kernel's poll: enabled for it, never cleared
//! here, and never a line that keeps firing.

use super::sci_rig::{gpes, SciRig};
use crate::events::{Policy, GBL, PWRBTN};
use crate::fadt_enc::{PM1_EN, PM1_STS};

const LEFT: Policy = Policy { power_button: false, sleep_button: false, left_to_poll: true };

fn enable(rig: &SciRig) -> u16 {
    rig.regs.0.borrow().get(PM1_EN)
}

fn status(rig: &SciRig) -> u16 {
    rig.regs.0.borrow().get(PM1_STS)
}

#[test]
fn the_enable_stays_on_for_the_poll_and_only_for_it() {
    let aml = gpes();
    let mut rig = SciRig::new(&aml, &[], LEFT);
    rig.set_pm1(PM1_STS, PWRBTN);
    rig.start();
    assert_eq!(enable(&rig), GBL | PWRBTN);
    assert_eq!(status(&rig), PWRBTN, "a press pending at the start is the poll's");
    let mut rig = SciRig::new(&aml, &[], Policy::default());
    rig.start();
    assert_eq!(enable(&rig), GBL, "nobody to read it, so it raises nothing");
}

#[test]
fn a_press_raises_one_sci_and_is_left_for_the_poll() {
    let aml = gpes();
    let mut rig = SciRig::new(&aml, &[], LEFT);
    rig.start();
    let mut io = rig.regs.clone();
    rig.set_pm1(PM1_STS, PWRBTN);
    let r = rig.events.on_sci(&mut io, &mut |_| Ok(())).unwrap();
    assert_eq!(r.fixed & PWRBTN, 0, "not reported here");
    assert_eq!(status(&rig) & PWRBTN, PWRBTN, "not cleared here");
    assert_eq!(enable(&rig), GBL, "the line falls");
    /* Nobody polls: it stays off, however long the loop runs. */
    for _ in 0..100 {
        rig.events.press_taken(&mut io).unwrap();
        assert_eq!(enable(&rig), GBL);
    }
    rig.set_pm1(PM1_STS, 0);
    rig.events.press_taken(&mut io).unwrap();
    assert_eq!(enable(&rig), GBL | PWRBTN, "armed for the next press");
    rig.set_pm1(PM1_STS, PWRBTN);
    rig.events.take_fixed(&mut io).unwrap();
    assert_eq!(enable(&rig), GBL, "the next press the same");
}

#[test]
fn a_button_served_here_is_never_left() {
    let aml = gpes();
    let both = Policy { power_button: true, ..LEFT };
    let mut rig = SciRig::new(&aml, &[], both);
    rig.start();
    let mut io = rig.regs.clone();
    rig.set_pm1(PM1_STS, PWRBTN);
    assert_eq!(rig.events.take_fixed(&mut io).unwrap(), PWRBTN);
    assert_eq!((status(&rig), enable(&rig)), (0, GBL | PWRBTN));
}
