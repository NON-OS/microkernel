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

/// Commands waiting to go out: the enable of every interface, the answers to MTP,
/// and one of a driver, so nothing MTP sends can fill it.
pub const QUEUE: usize = 16 + super::dchid_asks::ANSWERS + 1;
/// The longest command: the answer to a call of a function of the host.
pub const CMD_MAX: usize = 40;
pub const CMD_ENABLE_INTERFACE: u8 = 0xb4;
pub const CMD_ACK_GPIO_CMD: u8 = 0xa1;
pub const CMD_CALL_ANSWER: u8 = 0xb6;
/// A feature report set: group 2 in bits 7:6, request 0 in 5:0.
pub const COMM_FLAGS: u8 = 2 << 6;
/// A feature report asked for: group 2 in bits 7:6, request 1 in 5:0.
pub const FEATURE_GET: u8 = 2 << 6 | 1;
/// The most of an answer that is kept, its report ID first: the room Linux
/// gives the longest feature report it asks the trackpad for.
pub const ANSWER_MAX: usize = 32;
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
    /// Say which event came.
    Say(super::dchid_heard::Note),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Cmd {
    pub(super) iface: u8,
    pub(super) flags: u8,
    pub(super) bytes: [u8; CMD_MAX],
    pub(super) len: usize,
    pub(super) then: Then,
}

/// What the end of a command, answered or timed out, changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Then {
    Nothing,
    /// The phase of this interface: the command enables it.
    Enabled(u8),
    /// The answer is kept for `Start::answered`.
    Kept,
}

/// How a command given to `Start::send` ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer {
    /// It was answered, with return code 0.
    pub ok: bool,
    bytes: [u8; ANSWER_MAX],
    len: usize,
}

impl Answer {
    /// `data` as the device answered, cut to ANSWER_MAX as Linux cuts it.
    pub(super) fn new(ok: bool, data: &[u8]) -> Self {
        let (mut bytes, len) = ([0; ANSWER_MAX], data.len().min(ANSWER_MAX));
        bytes[..len].copy_from_slice(&data[..len]);
        Answer { ok, bytes, len }
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartError {
    /// More commands, or answers, than may wait.
    Full,
    /// More bytes than a command carries, or than the event itself says.
    TooLong,
}
