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

// The frames a program sends net.socks5 (Nym) and net.anon (Tor) on their
// service ports: SOCKS5 bytes over IPC, each frame opening with a marker so
// one with no bytes (has anything come?) can be sent at all. Stream bytes go
// numbered, and a frame asked again under the same number is given the
// answer the proxy kept, so bytes are never carried twice. A program holds
// several streams at once by naming each in its frames; the proxies key a
// conversation on the pid of the caller and that stream (capsule_socks5
// server/who.rs, capsule_net_anon server/socks/who.rs). The same frames as
// nonos_route_link frame.rs and frame_on.rs. No allocation and nothing from
// std, so the host proofs mount this file as it is.

/// Forget the conversation of this stream, ending its tunnel; the stream follows.
pub const RESET_ON: u8 = 3;

/// A numbered exchange: the marker, the stream, the number, then the bytes.
pub const NUMBERED_ON: u8 = 4;

/// The marker, stream and number in front of the bytes of a numbered exchange.
pub const HEAD: usize = 9;

/// The most stream bytes one frame carries: net.socks5 reads a request into
/// 34 KiB and net.anon into 32 KiB past its header.
pub const CARRY_MAX: usize = 16 * 1024;

/// The streams one program holds at either proxy (capsule_socks5 and
/// capsule_net_anon both bound a caller to 24, stream 0 among them).
pub const STREAMS_PER_CALLER: u32 = 24;

/// The streams a program names here: 1 to 23. Stream 0 is the conversation
/// of a frame that names none, and both proxies refuse a frame that names
/// it (capsule_net_anon server/socks/frame.rs).
pub const FIRST_NAMED: u32 = 1;

/// The number of the first exchange of a conversation, after its reset.
pub const FIRST_SEQ: u32 = 1;

/// The reset that ends stream `stream` conversation.
pub fn reset(stream: u32) -> [u8; 5] {
    let s = stream.to_le_bytes();
    [RESET_ON, s[0], s[1], s[2], s[3]]
}

/// The head of exchange `seq` on stream `stream`; the bytes follow it.
pub fn head(stream: u32, seq: u32) -> [u8; HEAD] {
    let (s, n) = (stream.to_le_bytes(), seq.to_le_bytes());
    [NUMBERED_ON, s[0], s[1], s[2], s[3], n[0], n[1], n[2], n[3]]
}

/// The number after `seq`, never zero; it only has to differ from the last.
pub fn next_seq(seq: u32) -> u32 {
    seq.wrapping_add(1).max(1)
}
