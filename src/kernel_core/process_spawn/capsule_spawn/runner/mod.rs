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

//! The verified spawn runner: preflight with cert, manifest, attestation,
//! publisher, peer and profile gates, the tier rule, install, the start a
//! spawn carries beside its spec, and the `spawn_verified` entry points
//! with and without argv.

mod attest_gate;
pub(crate) mod built_gate;
mod image_start;
mod install;
mod lab_net;
mod peers_gate;
pub(crate) mod preflight;
mod preflighted;
mod profile_gate;
mod profile_refuse;
mod publisher_gate;
pub(crate) use publisher_gate::takes_system_name;
mod secret_log;
mod setup_refuse;
mod start;
mod tier;
mod verified;
mod verified_argv;

#[cfg(feature = "nonos-staged-load")]
pub(crate) use image_start::spawn_staged;
pub(crate) use install::copy::{run as spawn_copy_install, CopyParams};
pub(crate) use install::local::{run as spawn_local_install, LocalParams};
#[cfg(feature = "nonos-staged-load")]
pub(crate) use install::StagedRun;
#[cfg(feature = "nonos-staged-load")]
pub(super) use profile_gate::check as profile_check;
pub(crate) use start::{Start, ToolStart};
pub(crate) use tier::{classify as classify_tier, Tier};
pub use verified::spawn_verified;
pub(crate) use verified::{spawn_verified_as, spawn_verified_start};
pub use verified_argv::spawn_verified_with_argv;
