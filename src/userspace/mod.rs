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
/*
 * Microkernel runtime: init bootstrap and the kernel-side mirrors for every
 * userland capsule the boot path spawns. Real capsule binaries live under
 * `userland/<name>/`; the mirror here only carries the signed embed bytes
 * (ELF + manifest + cert), the spawn entry, and liveness state. No protocol
 * logic lives in the kernel, that runs inside the spawned capsule.
 *
 * Kernel-resident `*_engine` wrappers live under `src/services/` and are not
 * real userspace. The CI grep gate in `nonos-ci/run-static-checks.sh` rejects
 * any new directory here whose name ends in `_service`.
 *
 * The network stack, the applications, the desktop, input and the platform
 * services are declared in their own files, by path, so their modules keep
 * their places under `crate::userspace`.
 */
mod apps;
mod desktop;
mod input;
mod network;
mod platform;
pub use apps::*;
pub use desktop::*;
pub use input::*;
pub use network::*;
pub use platform::*;

#[cfg(feature = "nonos-attest-refusal-smoketest")]
pub mod attest_refusal;
#[cfg(feature = "nonos-capsule-attack")]
pub mod capsule_attack;
pub mod capsule_clipboard;
pub mod capsule_desktop_shell;
pub mod capsule_driver_i2c_hid;
pub mod capsule_driver_usb_hid;
pub mod capsule_driver_usb_msc;
pub mod capsule_drives;
pub mod capsule_go_proof;
pub mod capsule_go_tests;
pub mod capsule_image_codec;
pub mod capsule_install;
pub mod capsule_installer;
pub mod capsule_linux;
pub mod capsule_login;
#[cfg(feature = "nonos-capsule-nonos-install")]
pub mod capsule_nonos_install;
pub mod capsule_nox_probe;
pub mod capsule_nox_settle;
pub mod capsule_payment;
pub mod capsule_process_manager;
pub mod capsule_proof_io;
#[cfg(feature = "nonos-capsule-recon-probe")]
pub mod capsule_recon_probe;
pub mod capsule_sd;
pub mod capsule_settings;
#[cfg(feature = "nonos-capsule-setup-wizard")]
pub mod capsule_setup_wizard;
pub mod capsule_shield;
#[cfg(feature = "nonos-capsule-shield-vectors")]
pub mod capsule_shield_vectors;
pub mod capsule_spawn_proof;
#[cfg(feature = "nonos-capsule-stage-reaper")]
pub mod capsule_stage_reaper;
pub mod capsule_std_proof;
pub mod capsule_tide;
pub mod capsule_tokio_smoke;
pub mod capsule_toolkit;
pub mod capsule_user_files;
pub mod init;
pub(crate) mod sign_holder;
pub mod tool_capsules;

pub use init::run_init;
