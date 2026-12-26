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

//! A controller whose interrupt never comes has its ports read by polling,
//! and goes back to waiting once one does (server/unheard.rs).

use super::controller::{Keyboard, MouseKind};
use super::serving::{deliver, serving};
use crate::server::pump::pump;
use crate::server::unheard::Unheard;

#[test]
fn keys_with_no_interrupt_turn_polling_on() {
    let (ctl, _port, mut ctx) = serving(Keyboard::PROMPT, MouseKind::Absent);
    assert!(!ctx.unheard.silent());
    for pass in 0..4 {
        assert!(!ctx.unheard.silent(), "after {pass} keys");
        deliver(&ctl, &mut ctx, &[(0x1E, false)]);
    }
    assert!(ctx.unheard.silent());
    pump(&mut ctx, &mut 0);
    assert!(ctx.unheard.silent(), "a pass with nothing to read changes nothing");
}

#[test]
fn an_interrupt_turns_it_off_and_one_late_interrupt_never_turns_it_on() {
    let mut line = Unheard::default();
    for _ in 0..1000 {
        line.pass(1, false);
        line.pass(0, true);
        assert!(!line.silent());
    }
    (0..9).for_each(|_| line.pass(3, false));
    assert!(line.silent());
    line.pass(1, true);
    assert_eq!(line, Unheard::default());
}
