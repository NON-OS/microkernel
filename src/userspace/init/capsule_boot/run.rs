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

//! `boot` spawns one capsule, then logs it, registers it with the lifecycle
//! and hands it to the supervisor, or notes and logs the failure;
//! `restart` starts a watched service again after it ended.

use crate::kernel_core::process_spawn::capsule_spawn::SpawnError;
use crate::services::lifecycle::{self, CapsuleState};
use crate::sys::boot_log;

pub(crate) fn boot(
    prefix: &'static str,
    name: &'static str,
    spawn_fn: fn() -> Result<(), SpawnError>,
    state_fn: fn() -> &'static CapsuleState,
) {
    match spawn_fn() {
        Ok(()) => {
            boot_log::ok(prefix, "capsule spawned");
            crate::sys::bringup::event(prefix, crate::sys::bringup::Ev::Spawned);
            lifecycle::register(lifecycle::Capsule { name, state: state_fn() });
            super::super::supervisor::watch(prefix, name, spawn_fn, state_fn);
        }
        Err(e) => {
            // A disk driver init will not or may not run is the end of its
            // group for the boot disk rule; any other failure leaves the
            // group waiting.
            if let Some(left_out) = refusal(e) {
                crate::hardware::block_device::spawn_refused(state_fn(), left_out);
            }
            super::failures::note(e);
            crate::sys::bringup::event(prefix, crate::sys::bringup::Ev::Failed);
            // A capsule the build or profile left out is a choice, as
            // failures::note counts it, and reads as one on the screen.
            let said = super::error::message(prefix, e);
            match e {
                SpawnError::FeatureDisabled | SpawnError::ProfileRefused => boot_log::info(&said),
                _ => boot_log::error(&said),
            }
        }
    }
}

/// Whether `e` says the capsule will never run this boot: left out by
/// choice (`Some(true)`), or refused by its trust checks (`Some(false)`).
fn refusal(e: SpawnError) -> Option<bool> {
    use SpawnError as E;
    match e {
        E::FeatureDisabled | E::ProfileRefused => Some(true),
        E::NonosIdCertRejected(_) | E::ManifestRejected(_) | E::AttestationRejected => Some(false),
        E::NoPeerList | E::ImageCeiling => Some(false),
        _ => None,
    }
}

/// Start a watched service again after it ended.
pub(crate) fn restart(prefix: &str, spawn_fn: fn() -> Result<(), SpawnError>) {
    match spawn_fn() {
        Ok(()) => boot_log::ok(prefix, "restarted after it ended"),
        Err(e) => boot_log::error(super::error::message(prefix, e).as_str()),
    }
}
