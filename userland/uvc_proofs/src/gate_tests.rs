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
//! The capture gate: no stream and no listing without CameraCapture, asked
//! at open and again at every start; one peer's stream at a time, read
//! and stopped by that peer alone; a stream the camera ended tells its
//! peer so (E_NODEV) until it starts again.

use crate::gate::{Session, CAMERA_CAPTURE};
use crate::wire::{E_BUSY, E_NODEV, E_PERM};

#[test]
fn without_camera_capture_nothing_opens_or_starts() {
    let mut s = Session::default();
    assert_eq!(s.open(false), Err(E_PERM));
    assert_eq!(s.start(7, false), Err(E_PERM));
    assert_eq!(s.streamer, None, "nothing streams");
    assert_eq!(CAMERA_CAPTURE, 137_438_953_472, "bit 37");
}

#[test]
fn one_peer_streams_and_only_it_reads_or_stops() {
    let mut s = Session::default();
    assert_eq!((s.open(true), s.start(7, true)), (Ok(()), Ok(())));
    assert_eq!(s.start(8, true), Err(E_BUSY), "another peer's stream runs");
    assert_eq!((s.own(7), s.own(8)), (Ok(()), Err(E_PERM)));
    assert_eq!(s.start(7, false), Err(E_PERM), "asked again at every start");
    s.stop();
    assert_eq!((s.own(7), s.start(8, true)), (Err(E_PERM), Ok(())));
}

#[test]
fn a_stream_whose_peer_died_is_let_go() {
    let mut s = Session::default();
    assert!(!s.reap(|_| false), "no stream, nothing to stop");
    assert_eq!(s.start(7, true), Ok(()));
    assert!(!s.reap(|p| p == 7), "a live peer keeps its stream");
    assert_eq!(s.start(8, true), Err(E_BUSY));
    assert!(s.reap(|p| p != 7), "the kernel says 7 is gone: stop the stream");
    assert_eq!((s.streamer, s.own(7)), (None, Err(E_PERM)));
    assert_eq!(s.start(8, true), Ok(()), "the next client is not turned away");
}

#[test]
fn a_stream_the_camera_ended_tells_its_peer_the_camera_is_gone() {
    let mut s = Session::default();
    assert_eq!(s.start(7, true), Ok(()));
    s.lose();
    s.stop();
    assert_eq!(s.own(7), Err(E_NODEV), "the camera went, not a refusal");
    assert_eq!(s.own(8), Err(E_PERM), "any other peer is refused");
    assert_eq!(s.start(8, true), Ok(()), "the camera is free for the next");
    assert_eq!(s.own(7), Err(E_NODEV), "still told, while another streams");
    s.stop();
    assert_eq!(s.start(7, true), Ok(()), "a new start clears it");
    assert_eq!(s.own(7), Ok(()));
}

#[test]
fn a_stop_or_a_dead_peer_is_no_lost_camera() {
    let mut s = Session::default();
    assert_eq!(s.start(7, true), Ok(()));
    s.stop();
    assert_eq!(s.own(7), Err(E_PERM), "a stop asked for is no camera gone");
    s.lose();
    assert_eq!((s.lost, s.own(7)), (None, Err(E_PERM)), "nothing streamed, nothing lost");
    assert_eq!(s.start(7, true), Ok(()));
    s.lose();
    assert!(!s.reap(|_| false), "no stream runs");
    assert_eq!((s.lost, s.own(7)), (None, Err(E_PERM)), "a dead peer is forgotten");
}
