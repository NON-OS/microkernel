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

//!
//! The boot profile, enforced where every verified capsule starts. On an
//! Air-Gapped, Safe Mode or Recovery boot no network driver or service runs,
//! whoever asks, and every other program loses the Network capability, so
//! nothing may start one later. Safe Mode also starts no audio and no game.
//! What kernel setup turned off is refused here the same way.
//! Each refusal is on the serial log by name.
//!

use crate::boot::handoff::{boot_profile, network_allowed, setup};
use crate::capabilities::Capability;

use super::super::spec::SpawnError;
use super::profile_refuse::refused;

pub(in super::super) fn check(name: &str) -> Result<(), SpawnError> {
    let profile = boot_profile();
    if refused(profile, name) {
        let mut l = crate::sys::serial::Line::new();
        l.str(b"[PROFILE] ").str(profile.name().as_bytes());
        l.str(b": not started: ").str(name.as_bytes()).end();
        return Err(SpawnError::ProfileRefused);
    }
    if let Some(why) = super::setup_refuse::refused(&setup(), name) {
        let mut l = crate::sys::serial::Line::new();
        l.str(b"[SETUP] ").str(why.as_bytes()).str(b": not started: ");
        l.str(name.as_bytes()).end();
        return Err(SpawnError::ProfileRefused);
    }
    Ok(())
}

/* Whether `caps` call the gate below to withhold the Debug they offer. */
pub(in super::super) fn withholds_debug(caps: u64) -> bool {
    super::secret_log::unlogged(caps, cfg!(feature = "nonos-dev-attest")) != caps
}

/*
 * The caps a capsule runs with under the profile and the setup of this boot, with Debug
 * withheld from a holder of keys, input or a secret off the dev profile, and
 * the raw network bits withheld outside a lab build.
 */
pub(in super::super) fn caps(caps: u64) -> u64 {
    let caps = super::secret_log::unlogged(caps, cfg!(feature = "nonos-dev-attest"));
    let caps = super::lab_net::spawn_lab_mask(caps, cfg!(feature = "nonos-lab-raw-net"));
    if network_allowed() {
        caps
    } else {
        caps & !Capability::Network.bit()
    }
}
