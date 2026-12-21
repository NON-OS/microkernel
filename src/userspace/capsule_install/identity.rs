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

//! Whether a process is one of the kernel's own disk installers, for
//! MkTpmOwner's SEAL (NKA-2026-006). Two embedded installers write an
//! installation to disk: the window (`capsule_install`, spawned here) and
//! the command line (`install-cli`, a tool capsule, tool_capsules/run.rs).
//! A process is the installer when both hold:
//!
//! - its pid is the one the kernel recorded when it spawned that installer
//!   from its embedded image, and the process is still alive;
//! - the measurement the spawn gate recorded for it in the attestation
//!   registry is the kernel's own BLAKE3 of that same embedded image,
//!   computed once and kept.
//!
//! A capsule that only takes the installer's name fails the second check.
//! `capsule_nonos_install` writes no disk (its write steps are pending) and
//! is never the installer here.

use core::sync::atomic::{AtomicU32, Ordering};

use spin::Once;

use super::embed::INSTALL_ELF;
use super::state::shared_state;
use crate::process::core::PROCESS_TABLE;
use crate::security::attest_registry::attested_of;
use crate::security::capsule_attest::MeasuredImage;

/// The pid of the command-line installer the kernel spawned last; 0 for none.
static CLI_PID: AtomicU32 = AtomicU32::new(0);

static WINDOW_MEASUREMENT: Once<[u8; 32]> = Once::new();
static CLI_MEASUREMENT: Once<[u8; 32]> = Once::new();

/// The kernel spawned the command-line installer as `pid`.
pub fn record_cli(pid: u32) {
    CLI_PID.store(pid, Ordering::Release);
}

/// `pid`, recorded for an installer image `elf` whose measurement `cached`
/// keeps, is that installer, alive, and attested under that image.
fn is(pid: u32, recorded: u32, elf: &'static [u8], cached: &Once<[u8; 32]>) -> Option<[u8; 32]> {
    if elf.is_empty() || pid == 0 || pid != recorded || PROCESS_TABLE.find_by_pid(pid).is_none() {
        return None;
    }
    let ours = *cached.call_once(|| *MeasuredImage::of(elf).digest());
    let attested = attested_of(pid)?.measurement;
    (attested == ours).then_some(attested)
}

/// The installer's measurement when `pid` is one of the kernel's disk
/// installers, `None` otherwise.
pub fn installer_measurement(pid: u32) -> Option<[u8; 32]> {
    let window = shared_state();
    if window.is_alive() {
        if let Some(m) = is(pid, window.pid(), INSTALL_ELF, &WINDOW_MEASUREMENT) {
            return Some(m);
        }
    }
    let cli = crate::userspace::tool_capsules::embedded_elf(b"tool.install")?;
    is(pid, CLI_PID.load(Ordering::Acquire), cli, &CLI_MEASUREMENT)
}
