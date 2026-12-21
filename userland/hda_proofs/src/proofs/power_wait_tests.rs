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

//! The codec's power-up is bounded both ways it can fail: a codec that
//! answers but never reaches D0 is given up once its 500 ms wait ends, and
//! one that reports the error bit every time is asked again ten times, the
//! whole step each time, and then given up. Neither waits for ever.

use std::time::{Duration, Instant};

use crate::constants::{
    POWER_ACTUAL_SHIFT, POWER_D0, POWER_ERROR, VERB_GET_POWER_STATE, VERB_SET_POWER_STATE,
};
use crate::controller::codec::power::up;
use crate::controller::codec::walk::walk;
use crate::error::HdaError;
use crate::proofs::fixtures::{alc236_hp, sim_codec};
use crate::proofs::program_sim::short;
use crate::sim;

/// The ALC236 answering every GET_POWER_STATE with `power`; the result of
/// powering it up, how long that took, and the verbs it sent.
fn power_up(power: u32) -> (Result<(), HdaError>, Duration, Vec<u32>) {
    let mut c = sim_codec(&alc236_hp());
    c.power = power;
    let s = sim::start(vec![(0, c)]);
    let mut link = s.link();
    let codec = walk(&mut link, 0).unwrap().unwrap();
    let (before, t) = (s.sent().len(), Instant::now());
    let got = up(&mut link, &codec);
    (got, t.elapsed(), s.sent()[before..].to_vec())
}

fn count(sent: &[u32], cmd: u32) -> usize {
    sent.iter().filter(|&&c| c == cmd).count()
}

#[test]
fn a_codec_that_reaches_d0_is_up_after_one_read() {
    let (got, _, sent) = power_up(0);
    assert_eq!(got, Ok(()));
    assert_eq!(count(&sent, short(1, VERB_GET_POWER_STATE, 0)), 1);
}

#[test]
fn a_codec_held_in_d3_is_given_up_once_its_wait_ends() {
    let d3 = 3 << POWER_ACTUAL_SHIFT;
    let (got, took, sent) = power_up(d3);
    assert_eq!(got, Err(HdaError::CodecPowerTimeout));
    assert!(took >= Duration::from_millis(500), "given up before the wait ended: {took:?}");
    assert!(took < Duration::from_secs(5), "the wait did not end: {took:?}");
    let set = short(1, VERB_SET_POWER_STATE, POWER_D0 as u16);
    assert_eq!(count(&sent, set), 1, "a codec that answers is not set again");
}

#[test]
fn a_codec_that_always_errs_is_tried_ten_times_then_given_up() {
    let (got, took, sent) = power_up(POWER_ERROR);
    assert_eq!(got, Err(HdaError::CodecPowerTimeout));
    let set = short(1, VERB_SET_POWER_STATE, POWER_D0 as u16);
    assert_eq!(count(&sent, set), 10, "the whole step ten times");
    assert_eq!(count(&sent, short(1, VERB_GET_POWER_STATE, 0)), 10, "one read a try");
    assert!(took < Duration::from_secs(5), "the tries did not end: {took:?}");
}
