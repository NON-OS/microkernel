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

//! A stream open with no slot free to the caller is answered E_BUSY, and
//! the player says every stream is in use. Before, it was E_INVAL, the
//! answer to a malformed request, and the player said only that the open
//! was rejected.

use crate::server::streams::{open_status, StreamTable, E_BUSY, E_OK, PER_OWNER};

const A: u32 = 41;
const PLAYER: &str = include_str!("../../capsule_audio_player/src/audio_client/call.rs");

#[test]
fn an_open_with_no_slot_free_is_busy_not_invalid() {
    let mut t = StreamTable::new();
    for _ in 0..PER_OWNER {
        let (status, id) = open_status(t.open(A));
        assert_eq!(status, E_OK);
        assert_ne!(id, 0);
    }
    assert_eq!(open_status(t.open(A)), (E_BUSY, 0), "past the caller's share");
    assert_eq!(E_BUSY, nonos_audio_proto::E_BUSY, "the server and the wire agree");
    assert_ne!(E_BUSY, nonos_audio_proto::E_INVAL);
}

#[test]
fn the_player_says_every_stream_is_in_use() {
    assert!(PLAYER.contains("E_BUSY => return Err(STREAMS_TAKEN),"));
    assert!(nonos_audio_proto::STREAMS_TAKEN.contains("in use"));
}
