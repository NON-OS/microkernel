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

//! The parked flip at its edges: a stopped pipe times out, a refused grant or
//! none falls back to the poll, Haswell writes only the surface, and a
//! misaligned surface is refused before any write.

use super::flip_park_tests::{go, quiet, rig};
use super::flip_tests::{BACK, FRONT};
use crate::engine::error::Error;
use crate::engine::flip_park::flip_parked;
use crate::engine::gen::{GEN7_5, GEN9};
use crate::engine::irq_regs::irq_regs;
use crate::engine::park::{Blank, NoPark, Park};
use crate::engine::pipe::Pipe;
use crate::engine::plane_regs as r;
use crate::model::Polls;

#[test]
fn a_stopped_pipe_times_out_and_keeps_its_interrupt() {
    let (mut m, mut park) = rig();
    park.stopped = true;
    let mut blank = Blank::Irq;
    assert_eq!(go(&mut m, &mut park, &mut blank, BACK, 4), Err(Error::Timeout));
    assert_eq!(m.0.borrow().get(r::plane_surflive(Pipe::A, 1)), FRONT);
    // An unplug is not the interrupt failing.
    assert_eq!(blank, Blank::Irq);
    assert!(park.waits.len() >= 2);
    assert!(quiet(&m.0.borrow()));
}

#[test]
fn a_refused_grant_falls_back_to_the_poll() {
    let (mut m, mut park) = rig();
    park.refused = true;
    m.0.borrow_mut().period = 3;
    let mut blank = Blank::Irq;
    go(&mut m, &mut park, &mut blank, BACK, 50).unwrap();
    assert_eq!((park.waits.len(), blank), (1, Blank::Poll));
    assert_eq!(m.0.borrow().get(r::plane_surflive(Pipe::A, 1)), BACK);
    assert!(quiet(&m.0.borrow()));
}

#[test]
fn no_grant_and_haswell_write_only_the_surface() {
    for (gen, bound) in [(&GEN9, false), (&GEN7_5, true)] {
        let (mut m, mut park) = rig();
        m.0.borrow_mut().period = 3;
        m.0.borrow_mut().writes.clear();
        let mut none = NoPark;
        let p: &mut dyn Park = if bound { &mut park } else { &mut none };
        let irq = (irq_regs(gen, Pipe::A), p, &mut Blank::Irq);
        flip_parked(&mut m, Pipe::A, BACK, &Polls::new(50), irq).unwrap();
        assert_eq!(m.0.borrow().writes, vec![(r::plane_surf(Pipe::A, 1), BACK)]);
        assert!(park.waits.is_empty());
    }
}

#[test]
fn a_misaligned_surface_is_refused_before_any_write() {
    let (mut m, mut park) = rig();
    m.0.borrow_mut().writes.clear();
    let r = go(&mut m, &mut park, &mut Blank::Irq, BACK + 0x1000, 9);
    assert_eq!(r, Err(Error::Argument));
    assert!(m.0.borrow().writes.is_empty());
}
