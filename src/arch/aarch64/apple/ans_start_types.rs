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

//! The start of the ANS (ans_start.rs), step by step, how long each step may
//! take, and how a start or a run can end. The waits named after Linux are
//! those of AsahiLinux/linux at 8488d50bbc52 (one second for the boot status,
//! drivers/nvme/host/apple.c, and for each wait of RTKit,
//! drivers/soc/apple/rtkit.c); the others are chosen here.

use super::ans_namespace::BadNamespace;
use super::ans_queue::{Fault, SendError};
use super::rtkit_session_types::SessionError;

/// Turns one step may take while the clock stands still.
pub const TURNS_MAX: u32 = 1 << 20;
/// The three waits of the RTKit handshake.
pub const RTKIT_MS: u64 = 3000;
pub const BOOT_STATUS_MS: u64 = 1000;
/// A power state asked of RTKit.
pub const POWER_MS: u64 = 1000;
/// One admin command.
pub const ADMIN_MS: u64 = 10_000;
/// A normal shutdown of the controller.
pub const SHUTDOWN_MS: u64 = 5000;
/// The unit of CAP.TO, the wait for CSTS.RDY either way (NVMe 2.0, 3.1.3.1).
pub const READY_UNIT_MS: u64 = 500;

/// In the order they run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The coprocessor out of reset and running, or found running.
    Cpu,
    Rtkit,
    /// The firmware says it booted.
    BootStatus,
    /// The linear queue, the NVMMU and the admin ring, then enable.
    Enable,
    Ready,
    Identify,
    CreateIoCq,
    CreateIoSq,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Undo {
    /// The controller told to shut down; only when it was live and sound.
    Shutdown,
    /// CC.EN cleared, and CSTS.RDY waited for.
    Disable,
    /// AP power quiesced, then IOP power to sleep.
    Quiesce,
    Sleep,
    /// The coprocessor halted, the SART cleared, the memory given back.
    Release,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Up(Step),
    Live,
    Undoing(Undo),
    Down,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The owner asked.
    Asked,
    /// The coprocessor did not go into or out of reset.
    Reset,
    /// A register window that reads as nothing at all.
    NoDevice,
    Timeout(Step),
    Rtkit(SessionError),
    /// Enabled before this start: rings of someone else may be live.
    AlreadyEnabled,
    /// CAP does not allow this queue depth, page size or command set.
    Capability,
    /// CSTS.CFS: the controller failed.
    Fatal,
    Send(SendError),
    Queue(Fault),
    /// An admin command of this step failed with this status.
    Command(Step, u16),
    Namespace(BadNamespace),
}

/// What a finished stop left behind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ended {
    pub why: Why,
    /// Buffers of RTKit whose memory is kept for good.
    pub kept: usize,
    /// The memory of the rings, and of reads still out, is kept for good.
    pub rings_kept: bool,
}
