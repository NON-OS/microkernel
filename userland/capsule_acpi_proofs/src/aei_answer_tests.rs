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
//! Naming the machine's audio when it cannot play.
//! GPIO_EVENT's request read and its answer to a signal: the verb and
//! controller id before anything else, LIST with or without a pin, SIGNAL
//! only with one, and each outcome of the pin's method as its reply.

use crate::aei_answer::{answer, ask, head, Ask};
use crate::release::protocol::{EIO, ENOENT};
use nonos_aml::aei::{AeiError, Ran};
use nonos_aml::exec::{Fault, FaultKind};

fn req(verb: u8, id: u64, pin: Option<u16>) -> Vec<u8> {
    let mut r = vec![13, verb];
    r.extend_from_slice(&id.to_le_bytes());
    r.extend(pin.map(u16::to_le_bytes).into_iter().flatten());
    r
}

#[test]
fn the_verb_and_controller_come_first_and_a_short_request_is_none() {
    let r = req(1, 0x0102_0304_0506_0708, Some(9));
    assert_eq!(head(&r), Some((1, 0x0102_0304_0506_0708)));
    assert_eq!(head(&r[..10]), Some((1, 0x0102_0304_0506_0708)), "no pin is still a head");
    assert_eq!(head(&r[..9]), None, "the id cut");
    assert_eq!(head(&r[..1]), None, "no verb");
}

#[test]
fn list_takes_no_pin_and_signal_needs_one() {
    assert_eq!(ask(0, &req(0, 5, None)), Some(Ask::List));
    assert_eq!(ask(0, &req(0, 5, Some(3))), Some(Ask::List));
    assert_eq!(ask(1, &req(1, 5, Some(0x0a0b))), Some(Ask::Signal(0x0a0b)));
    assert_eq!(ask(1, &req(1, 5, None)), None, "a signal without its pin");
    assert_eq!(ask(1, &req(1, 5, Some(1))[..11]), None, "a pin cut short");
    assert_eq!(ask(2, &req(2, 5, Some(1))), None, "another verb");
}

#[test]
fn each_outcome_of_the_pins_method_has_its_reply() {
    assert_eq!(answer(Ok(Ran::Edge)), (0, vec![1]));
    assert_eq!(answer(Ok(Ran::Level)), (0, vec![2]));
    assert_eq!(answer(Ok(Ran::Evt)), (0, vec![3]));
    assert_eq!(answer(Err(AeiError::NotListed)), (ENOENT, vec![]));
    assert_eq!(answer(Err(AeiError::NoMethod)), (EIO, vec![]));
    assert_eq!(answer(Err(AeiError::Fault(Fault::new(FaultKind::Steps, 0, 0)))), (EIO, vec![]));
}
