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

//! Whether a DATA cell arriving with the delivery windows as they stand may
//! be taken. This side grants room only by its SENDMEs, and holds them back
//! while the buffer of a reader is above its high water: that is the only way it
//! can tell the exit to slow down. An exit that sends past the room it was
//! given is ignoring it, and every byte it sends lands in a stream buffer
//! here, so it is a protocol violation (tor-spec 7.3, 7.4) and the circuit
//! is closed rather than the cell kept. Pure, so the host proofs hold it.

/// The cell may be taken: the window of the circuit, at the last hop, and the
//those of / stream, when the cell names a stream this side holds, both have room.
pub fn within_windows(circuit: i32, stream: Option<i32>) -> bool {
    circuit > 0 && stream.is_none_or(|s| s > 0)
}

/// The cell came from the hop its streams run to, the last on the circuit.
/// A DATA cell any nearer hop made is that relay writing into a stream it
/// does not carry, and closes the circuit as a window violation does
/// (NKA-2026-124).
pub fn from_stream_hop(hop: usize, hops: usize) -> bool {
    hops.checked_sub(1) == Some(hop)
}
