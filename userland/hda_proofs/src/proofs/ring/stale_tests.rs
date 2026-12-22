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

//! A response already in the ring when a verb goes out answers some earlier
//! verb, not this one: it is let go before the verb is sent, and the verb
//! takes the answer that comes after it.

use super::{link_on, ANSWER, TO_0};
use crate::constants::{CORBWP, RIRBWP};
use crate::model::{rings, window};
use nonos_devmodel::run;

const STALE: u32 = 0x0bad_0bad;

#[test]
fn a_response_waiting_before_the_verb_is_not_its_answer() {
    let bar = window();
    let (corb, rirb) = rings(ANSWER);
    let mut link = link_on(&bar, corb.base(), rirb.base());
    rirb.present32(8, STALE);
    bar.present16(RIRBWP as usize, 1);
    let _part = run(&bar, |b| {
        if b.wrote16(CORBWP as usize) & 0xff == 1 {
            b.present16(RIRBWP as usize, 2);
        }
    });
    assert_eq!(link.send(TO_0), Ok(ANSWER));
}
