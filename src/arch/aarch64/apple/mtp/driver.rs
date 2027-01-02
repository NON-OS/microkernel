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

//! MTP brought up on the machine (docs/apple/input.md): its own IOMMU
//! domain, attached to the DART and stream the tree names, holds every
//! buffer its RTKit asks for; there is no identity or bypass mapping. On the
//! M5 that stream is 0, as its ADT `mapper-mtp` says, where Asahi Linux
//! M2 tree gives 1: the stage takes it from the ADT of the machine.
//!
//! The boot loader loads the firmware of MTP and leaves its CPU halted, so
//! `start` starts it (asc_cpu.rs), once its stream is attached, and returns;
//! one that runs already is woken. Each `Starting::step` takes it further and
//! none waits. If RTKit crashes, refuses or does not answer in time, its CPU
//! is halted, every run is unmapped and then freed (`mtp_hold`), and only then
//! is the domain dropped, which turns the stream off and frees its tables.

use crate::arch::aarch64::iommu::dart::backend::{address_width, was_left};
use crate::memory::iommu::{DeviceAddress, IommuDomain};

use super::super::asc_cpu::Cpu;
use super::super::asc_cpu_window::AscCpuWindow;
use super::super::asc_window::AscWindow;
use super::super::coproc_memory::CoprocMemory;
use super::super::coproc_memory_kernel::{DomainSpace, RunFrames};
use super::super::dockchannel::Channel;
use super::super::dockchannel_window::ChannelWindow;
use super::super::mtp_bring_up::{BringUp, Came};
use super::super::mtp_hold::{CpuAndMemory, Looked};
use super::super::mtp_range;
use super::super::mtp_state::{Off, Reached};
use super::super::mtp_why::{self, Stood};
use super::super::rtkit_session::Session;
use super::described::{described, left_out, range};
use super::sram;
use super::state;
use super::windows::{windows, Windows};

/// The CPU of MTP and the memory it was given. What its DART stopped is read
/// before they are taken back: the end of MTP may itself be stopped there.
type Memory = Looked<CpuAndMemory<AscCpuWindow, DomainSpace, RunFrames>>;

/// MTP running: its session, the memory its RTKit was given, and the
/// DockChannel its HID transport speaks over.
pub struct Mtp {
    pub session: Session<AscWindow>,
    pub memory: Memory,
    pub channel: Channel<ChannelWindow>,
}

/// MTP started or woken, its RTKit not running yet.
pub struct Starting {
    bring_up: BringUp<AscWindow>,
    memory: Memory,
    channel: Channel<ChannelWindow>,
}

/// What a step of the start came to.
pub enum Stepped {
    Waking(Starting),
    Up(Mtp),
}

/// Start MTP; Ok(None) where the device tree names none.
pub fn start(now: u64) -> Result<Option<Starting>, Off> {
    let info = match described() {
        Some(Ok(Some(info))) => *info,
        Some(Ok(None)) | None => return left_out().map_or(Ok(None), Err),
        Some(Err(_)) => return Err(Off::Tree),
    };
    let domain = IommuDomain::allocate()
        .map_err(|e| mtp_why::domain(e, was_left(info.dart, info.stream)))?;
    domain
        .attach_device(DeviceAddress::dart(info.dart, info.stream))
        .map_err(|e| mtp_why::attach(e, was_left(info.dart, info.stream)))?;
    let reach = 1u64.checked_shl(u32::from(address_width(info.dart).unwrap_or(0))).unwrap_or(0);
    let window = mtp_range::window(range(), reach);
    state::say_range(window);
    let memory = CoprocMemory::new(DomainSpace(domain), RunFrames, window.bounds());
    let memory = memory.ok_or(Off::NoMemory)?;
    let Windows { mailbox, channel, asc } = windows(&info)?;
    let cpu = Cpu::start(asc).map_err(|_| Off::NothingThere)?;
    let bring_up = match cpu.started_here() {
        true => BringUp::listen(mailbox, now),
        false => BringUp::wake(mailbox, now),
    };
    let held = CpuAndMemory { cpu, memory };
    let memory = Looked { held, look: state::look_at_end, named: sram::named };
    Ok(Some(Starting { bring_up, memory, channel }))
}

impl Starting {
    pub fn reached(&self) -> Reached {
        self.bring_up.phase().into()
    }

    pub fn step(self, now: u64) -> Result<Stepped, Off> {
        let Starting { bring_up, mut memory, channel } = self;
        // On an error `memory` was released: the CPU halted, runs unmapped,
        // then freed. The domain goes with it here, turning the stream of MTP
        // off; a run whose unmap failed keeps its memory out of the allocator,
        // and if the stream will not go off either, the domain keeps its
        // tables.
        // A start that ends in silence heard nothing since.
        let (phase, (iop, ap)) = (bring_up.phase(), bring_up.power());
        match bring_up.step(&mut memory, now) {
            Ok(Came::Waking(bring_up)) => {
                Ok(Stepped::Waking(Starting { bring_up, memory, channel }))
            }
            Ok(Came::Up(session)) => Ok(Stepped::Up(Mtp { session, memory, channel })),
            Err(failed) => {
                let (found, left) = memory.held.cpu.found_and_left();
                state::say_cpu(found, left);
                state::say_power(iop, ap);
                Err(Stood { phase, iop, ap, found, left }.why(failed.why.into()))
            }
        }
    }
}
