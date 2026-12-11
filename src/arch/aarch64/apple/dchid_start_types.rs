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

//! What the start of the HID transport (dchid_start.rs) holds and says.

/// Commands waiting to go to interface 0.
pub const QUEUE: usize = 16;
/// The longest command: a GPIO acknowledgement of the bytes of a GPIO event.
pub const CMD_MAX: usize = 32;
pub const CMD_ENABLE_INTERFACE: u8 = 0xb4;
pub const CMD_ACK_GPIO_CMD: u8 = 0xa1;
/// A feature report set: group 2 in bits 7:6, request 0 in 5:0.
pub const COMM_FLAGS: u8 = 2 << 6;
/// What Linux answers a GPIO command it cannot carry out with.
pub const GPIO_REFUSED: u32 = 0xe000_f00d;
/// The GPIO command that pulses the line.
pub const GPIO_PULSE: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Announced, with more init packets to come.
    Announcing,
    /// Announced in full, waiting for the STM interface to be ready.
    Deferred,
    Enabling,
    Enabled,
    Ready,
    /// Its enable was refused or timed out.
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Iface {
    pub name: [u8; 16],
    pub name_len: usize,
    pub phase: Phase,
    /// The GPIO it asked for, by id.
    pub gpio: Option<u16>,
}

impl Iface {
    pub fn name(&self) -> &[u8] {
        &self.name[..self.name_len]
    }
}

/// What the caller does after an event, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Pulse the GPIO this interface asked for, then let the queued
    /// acknowledgement go.
    PulseGpio { iface: u8, gpio: u16 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Cmd {
    pub(super) bytes: [u8; CMD_MAX],
    pub(super) len: usize,
    /// The interface an enable is for.
    pub(super) enables: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartError {
    /// More commands than the queue holds.
    Full,
    /// A GPIO event longer than an acknowledgement can carry.
    TooLong,
}
