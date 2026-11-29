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

//! A status ask says how far the network has got. Before, a cold net.anon
//! refused every CONNECT with no word of how far its bootstrap was.

use super::socks::front::Front;
use super::socks::tunnel::{Far, Progress};
use super::socks_fake::fake;
use super::socks_frames::{handshake, PID};

const STATUS: u8 = 3;
const STATUS_ASK: u8 = 6;

#[test]
fn a_status_ask_says_how_far_and_touches_no_conversation() {
    let (mut front, mut t) = (Front::default(), fake());
    t.far = Far::Open;
    handshake(&mut front, &mut t);
    t.progress = Progress::of(1, false, false, false, 0);
    assert_eq!(front.serve(&mut t, PID, &[STATUS_ASK]), [STATUS, 2, 0, 2, 5, 0, 0]);
    assert!(t.closed.is_empty(), "the open stream is left alone");
}

/* Format 2: availability and its reason follow the five bytes of format 1. */
#[test]
fn a_status_ask_says_tor_is_unavailable_and_why() {
    let (mut front, mut t) = (Front::default(), fake());
    t.far = Far::Open;
    handshake(&mut front, &mut t);
    t.progress = Progress::of(2, false, false, false, 0);
    t.progress.available = (2, 5);
    assert_eq!(front.serve(&mut t, PID, &[STATUS_ASK]), [STATUS, 2, 0, 3, 5, 2, 5]);
    t.progress = Progress::of(3, false, true, true, 1);
    t.progress.available = (1, 0);
    assert_eq!(front.serve(&mut t, PID, &[STATUS_ASK]), [STATUS, 2, 1, 5, 5, 1, 0]);
}

#[test]
fn each_bootstrap_stage_is_its_own_step() {
    assert_eq!(Progress::of(0, false, false, false, 0).step, 1);
    assert_eq!(Progress::of(1, false, false, false, 0).step, 2);
    assert_eq!(Progress::of(2, false, false, false, 0).step, 3);
    assert_eq!(Progress::of(3, false, false, false, 0).step, 4, "no link to a guard yet");
    let building = Progress::of(3, false, true, true, 0);
    assert_eq!((building.step, building.ready), (5, false), "linked, no circuit yet");
    let ready = Progress::of(3, false, true, true, 1);
    assert_eq!((ready.step, ready.ready), (5, true));
    let refreshing = Progress::of(1, true, true, true, 2);
    assert!(refreshing.ready, "a consensus being refreshed still serves");
}
