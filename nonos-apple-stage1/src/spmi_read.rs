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

//! Reading registers of the power chip over its SPMI bus, as the controller
//! of the M5 does it: one command word in, one header and the bytes out.
//! Only the 16-bit addressed read is ever sent, so nothing here can change a
//! register of the chip. Each wait is bounded, and a controller that is not
//! idle, does not answer or answers another command gives no bytes.

/// Offsets in the window of the controller.
pub const STATUS: u64 = 0x200;
pub const COMMAND: u64 = 0x210;
pub const REPLY: u64 = 0x220;
pub const EVENT: u64 = 0x620;
/// STATUS: no command waits, no reply waits.
pub const COMMANDS_EMPTY: u32 = 1 << 14;
pub const REPLIES_EMPTY: u32 = 1 << 30;
/// EVENT: a reply arrived; written back to clear it.
pub const REPLIED: u32 = 1 << 0;
/// The end of the registers used.
pub const WINDOW_LEN: u64 = EVENT + 4;

/// Extended read with a 16-bit address, its length less one in bits 2:0.
const READ_LONG: u32 = 0x38;
/// The last command of a batch.
const LAST: u32 = 1 << 15;
/// The bytes of one read here, and their acknowledge bits in the header.
pub const LEN: usize = 6;
const ACKED: u32 = (1 << LEN) - 1;
/// Tries of each wait, `pause` apart.
pub const TRIES: u32 = 5000;

/// The registers of the controller, and a pause of a few microseconds.
pub trait Bus {
    fn read(&mut self, at: u64) -> u32;
    fn write(&mut self, at: u64, value: u32);
    fn pause(&mut self);
}

/// The command word that reads `LEN` bytes at `address` of chip `device`.
pub fn command(device: u8, address: u16) -> u32 {
    let device = u32::from(device & 0xf) << 8;
    u32::from(address) << 16 | LAST | device | READ_LONG | (LEN as u32 - 1)
}

fn until(bus: &mut impl Bus, at: u64, done: impl Fn(u32) -> bool) -> Option<()> {
    for _ in 0..TRIES {
        if done(bus.read(at)) {
            return Some(());
        }
        bus.pause();
    }
    None
}

fn reply(bus: &mut impl Bus) -> Option<u32> {
    until(bus, STATUS, |s| s & REPLIES_EMPTY == 0)?;
    Some(bus.read(REPLY))
}

/// `LEN` bytes at `address`, or None. A reply that comes late stays in the
/// queue, and the read after it is refused by the check for an idle one.
pub fn read(bus: &mut impl Bus, device: u8, address: u16) -> Option<[u8; LEN]> {
    let idle = COMMANDS_EMPTY | REPLIES_EMPTY;
    if bus.read(STATUS) & idle != idle {
        return None;
    }
    let word = command(device, address);
    bus.write(COMMAND, word);
    until(bus, EVENT, |e| e & REPLIED != 0)?;
    bus.write(EVENT, REPLIED);
    let header = reply(bus)?;
    let (low, high) = (reply(bus)?, reply(bus)?);
    if (header ^ word) & 0xfff != 0 || header >> 16 != ACKED {
        return None;
    }
    let mut out = [0; LEN];
    out[..4].copy_from_slice(&low.to_le_bytes());
    out[4..].copy_from_slice(&high.to_le_bytes()[..LEN - 4]);
    Some(out)
}
