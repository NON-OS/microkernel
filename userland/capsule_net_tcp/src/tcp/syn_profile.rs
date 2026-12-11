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

//! SYN and SYN-ACK shape: with `normalised-syn`, window 29200 and an MSS option plus
//! a window scale of 0 when offered; without it, window 8192 and no options.

/*
 * What this stack SYN and SYN-ACK look like on the wire. Without the
 * profile they carry no options and a window of 8192: no mainstream system
 * sends that shape, and a peer that sees no MSS option falls back to 536
 * bytes a segment (RFC 9293 3.7.1). The normalised profile carries an MSS of
 * 1460, a window scale option (RFC 7323) and the 29200-byte window Linux sent
 * on its SYNs for most of the 3.x and 4.x series. The scale this end names is
 * 0: its receive window fits 16 bits, and offering the option is what lets it
 * read the scaled windows of a peer. A SYN-ACK carries it only when the SYN did.
 * SACK-permitted and timestamps are not offered: the stack implements
 * neither, and offering one would commit it to behaviour it does not have.
 *
 * The profile is the default feature of the capsule `normalised-syn`, signed off
 * as a separate step; a build with
 * --no-default-features sends the old shape.
 */

pub const NORMALISED: bool = cfg!(feature = "normalised-syn");

const KIND_MSS: u8 = 2;
const KIND_NOP: u8 = 1;
const KIND_WSCALE: u8 = 3;
/// The shift the windows of this end carry: none.
pub const OWN_SHIFT: u8 = 0;
const LEGACY_WINDOW: u16 = 8192;
const NORMALISED_WINDOW: u16 = 29200;

/// The window a SYN or SYN-ACK advertises, and the receive window held
/// until the first segment of data moves it.
pub fn syn_window(normalised: bool) -> u16 {
    if normalised {
        NORMALISED_WINDOW
    } else {
        LEGACY_WINDOW
    }
}

/// The options area of a SYN or SYN-ACK: empty, the MSS option, or the MSS
/// and a window scale behind a no-operation when `scale` offers one. Always a
/// whole number of 32-bit words, as the data offset counts them.
pub fn syn_options(normalised: bool, mss: u16, scale: bool) -> ([u8; 8], usize) {
    if !normalised {
        return ([0; 8], 0);
    }
    let m = mss.to_be_bytes();
    let area = [KIND_MSS, 4, m[0], m[1], KIND_NOP, KIND_WSCALE, 3, OWN_SHIFT];
    (area, if scale { 8 } else { 4 })
}
