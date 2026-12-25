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

//! An embedded controller that stopped answering, in words a person reads,
//! said after the counted line the tools read (`serve::say_off`). Most
//! laptops read their battery, charger, lid and temperatures through it,
//! so each line says what stops and for how long. Pure: the host proofs
//! mount this file as it is.

use nonos_aml::ec::{Health, Off, TRIALS};

pub(crate) const ASKED_AGAIN: &[u8] =
    b"The embedded controller is asked again after it stopped answering";

/// Said when one transaction is not answered within `TRANSACTION_MS`.
pub(crate) const TIMED_OUT: &[u8] = b"The embedded controller did not answer within half a \
    second: what the firmware was reading through it is not known this time";

/// Said when an evaluation that waited on the EC ran out of its time budget
/// (`ExecLimits::DEFAULT.time_ms`).
pub(crate) const EVAL_STOPPED: &[u8] = b"The firmware's code ran past its ten seconds while \
    waiting on the embedded controller and was stopped: what it was reading is not known \
    this time";

/// The same, for a reading that runs under the shorter budget
/// (`ExecLimits::STATUS.time_ms`): a battery's state, a temperature.
pub(crate) const READ_STOPPED: &[u8] = b"The firmware's code ran past its second and a half \
    while waiting on the embedded controller and was stopped: what it was reading is not \
    known this time";

/// Said when one pass met more events than it reads (`MAX_QUERIES`): the
/// rest are read on the loop's next turn, not left for the EC's next SCI.
pub(crate) const BEHIND: &[u8] = b"The embedded controller had more events waiting than one \
    pass reads (32): the rest are read at once, none left behind";

/// An event the EC raised that firmware gives no _Qxx for, around its
/// number in hexadecimal.
pub(crate) const NO_METHOD: (&[u8], &[u8]) = (
    b"The embedded controller reported an event (",
    b") the firmware gives no code for; it is passed over",
);

/// An event whose _Qxx failed, around its number in hexadecimal.
pub(crate) const FAULTED: (&[u8], &[u8]) = (
    b"The firmware's code for an embedded controller event (",
    b") failed: what it was to report this time is not known",
);

const WAITING: &[u8] = b"The embedded controller stopped answering: the battery, charger, \
    lid and temperature readings that go through it are not read until it is asked again \
    shortly";
const STALLED: &[u8] = b"The embedded controller stopped answering again: it is left alone \
    until the next boot, and the battery, charger, lid and temperature readings that go \
    through it are not read";
const SPENT: &[u8] = b"The embedded controller stopped answering too often: it is left alone \
    until the next boot, and the battery, charger, lid and temperature readings that go \
    through it are not read";
const FLOODED: &[u8] = b"The embedded controller kept sending events without end: it is left \
    alone until the next boot, and the battery, charger, lid and temperature readings that \
    go through it are not read";

/// The line for an EC just turned off; None while it is on. A stall says
/// it is asked again only while `Health::retry` has a trial left for it.
pub(crate) fn off_words(h: &Health) -> Option<&'static [u8]> {
    Some(match h.off? {
        Off::Stalled if h.trials() < TRIALS => WAITING,
        Off::Stalled => STALLED,
        Off::Spent => SPENT,
        Off::Flooded => FLOODED,
    })
}
