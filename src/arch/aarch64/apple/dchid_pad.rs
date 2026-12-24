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

//! The trackpad behind MTP brought up (docs/apple/input-pad.md), once the
//! transport is started and has nothing else to send, so its keyboard goes
//! first. As Asahi Linux does it (AsahiLinux/linux at 8488d50bbc52,
//! drivers/hid/dockchannel-hid/dockchannel-hid.c, dchid_open and
//! dchid_start_interface): once the interface is enabled its firmware is
//! named to interface 0 by device address and length, the interface is
//! reset with state 0 and then 2, whose answers Linux does not hold it to,
//! and it has 2 seconds to say it is ready. One that is ready already is
//! sent no firmware. Then it is asked for feature report 0xd9, the range of
//! its coordinates (drivers/hid/hid-magicmouse.c, magicmouse_open), which
//! needs the firmware. No mode is set: that file sends the multitouch
//! switch to no pad behind MTP.
//!
//! An interface that asked for a GPIO is reset through that line, so while
//! the kernel cannot drive it (`Start::gpio_pulse`) nothing is loaded. No
//! step waits, every wait ends, and no failure touches another interface.
//! Pure: the caller puts the firmware where the device reaches it.

use super::dchid_start::{Answer, Phase, Start, COMM_FLAGS, FEATURE_GET};

/// Linux: START_TIMEOUT_MS 2000.
pub const READY_NS: u64 = 2_000_000_000;
/// The interface of the trackpad, as MTP names it.
pub const NAME: &[u8] = b"multi-touch";
pub const CMD_RESET_INTERFACE: u8 = 0x40;
pub const CMD_SEND_FIRMWARE: u8 = 0x95;
/// The feature report that gives the range of the coordinates.
pub const SURFACE_REPORT: u8 = 0xd9;

/// Why the trackpad stays off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PadOff<E> {
    /// MTP refused to enable its interface, or did not answer.
    NotEnabled,
    /// It is reset by a line the kernel does not drive.
    ResetLine,
    /// No firmware to load, as the caller says.
    Firmware(E),
    /// MTP did not take the firmware or a command.
    NotLoaded,
    NotReady,
    /// It did not say how large its surface is.
    NoSurface,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Told<E> {
    Nothing,
    /// The answer of interface `iface` to the request for its surface; its
    /// reports follow.
    Surface {
        iface: u8,
        answer: Answer,
    },
    Off(PadOff<E>),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum State {
    /// Its interface is not enabled yet, or the transport is busy.
    #[default]
    Waiting,
    Loading(u8),
    /// A reset is out, with the state it carries.
    Resetting(u8, u8),
    /// It has until this time to say it is ready.
    Starting(u8, u64),
    Asking(u8),
    /// Up or off: nothing more is done.
    Over,
}

#[derive(Default)]
pub struct Pad(State);

impl Pad {
    /// One step at monotonic time `now`. `load` puts the firmware for the
    /// interface it is given where the device reaches it, and says its
    /// device address and length; it is called once at most.
    pub fn step<E>(
        &mut self,
        start: &mut Start,
        now: u64,
        load: impl FnOnce(u8) -> Result<(u64, u32), E>,
    ) -> Told<E> {
        match self.next(start, now, load) {
            Ok((state, told)) => {
                self.0 = state;
                told
            }
            Err(why) => {
                self.0 = State::Over;
                Told::Off(why)
            }
        }
    }

    fn next<E>(
        &self,
        start: &mut Start,
        now: u64,
        load: impl FnOnce(u8) -> Result<(u64, u32), E>,
    ) -> Result<(State, Told<E>), PadOff<E>> {
        let state = match self.0 {
            State::Waiting => match found(start) {
                Some((_, Phase::Failed, _)) => return Err(PadOff::NotEnabled),
                Some((_, Phase::Enabled | Phase::Ready, _)) if !start.idle() => State::Waiting,
                Some((i, Phase::Ready, _)) => ask(start, i)?,
                Some((_, Phase::Enabled, true)) if !start.gpio_pulse => {
                    return Err(PadOff::ResetLine)
                }
                Some((i, Phase::Enabled, _)) => {
                    let (at, len) = load(i).map_err(PadOff::Firmware)?;
                    send(start, 0, COMM_FLAGS, &firmware(i, at, len), PadOff::NotLoaded)?;
                    State::Loading(i)
                }
                _ => State::Waiting,
            },
            State::Loading(i) => match start.answered() {
                None => self.0,
                Some(a) if a.ok => reset(start, i, 0)?,
                Some(_) => return Err(PadOff::NotLoaded),
            },
            State::Resetting(i, state) => match (start.answered(), state) {
                (None, _) => self.0,
                (Some(_), 0) => reset(start, i, 2)?,
                (Some(_), _) => State::Starting(i, now.saturating_add(READY_NS)),
            },
            State::Starting(i, until) => match found(start) {
                Some((_, Phase::Ready, _)) => ask(start, i)?,
                _ if now >= until => return Err(PadOff::NotReady),
                _ => self.0,
            },
            State::Asking(iface) => match start.answered() {
                None => self.0,
                Some(answer) if answer.ok => {
                    return Ok((State::Over, Told::Surface { iface, answer }))
                }
                Some(_) => return Err(PadOff::NoSurface),
            },
            State::Over => State::Over,
        };
        Ok((state, Told::Nothing))
    }
}

/// The interface of the trackpad, its phase, and whether it asked for a GPIO.
fn found(start: &Start) -> Option<(u8, Phase, bool)> {
    let mut ifaces = (0u8..).zip(&start.ifaces);
    ifaces.find_map(|(i, f)| f.filter(|f| f.name() == NAME).map(|f| (i, f.phase, f.gpio.is_some())))
}

/// The command that names the firmware: two bytes Linux sends as 2 and 0,
/// the interface, the device address le64, the length le32.
fn firmware(iface: u8, at: u64, len: u32) -> [u8; 16] {
    let mut msg = [0; 16];
    msg[..4].copy_from_slice(&[CMD_SEND_FIRMWARE, 2, 0, iface]);
    msg[4..12].copy_from_slice(&at.to_le_bytes());
    msg[12..].copy_from_slice(&len.to_le_bytes());
    msg
}

fn reset<E>(start: &mut Start, i: u8, state: u8) -> Result<State, PadOff<E>> {
    send(start, 0, COMM_FLAGS, &[CMD_RESET_INTERFACE, 1, i, state], PadOff::NotLoaded)?;
    Ok(State::Resetting(i, state))
}

fn ask<E>(start: &mut Start, i: u8) -> Result<State, PadOff<E>> {
    send(start, i, FEATURE_GET, &[SURFACE_REPORT], PadOff::NoSurface)?;
    Ok(State::Asking(i))
}

/// Queue a command; `why` when the queue is full.
fn send<E>(
    start: &mut Start,
    iface: u8,
    flags: u8,
    msg: &[u8],
    why: PadOff<E>,
) -> Result<(), PadOff<E>> {
    start.send(iface, flags, msg).map_err(|_| why)
}
