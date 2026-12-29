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

mod app_orchestrator;
mod apps;
mod apps_tools;
mod apps_work;
mod boot;
mod core;
#[cfg(not(feature = "microkernel-input-probe"))]
mod desktop_fleet;
#[cfg(not(feature = "microkernel-input-probe"))]
mod desktop_services;
mod device_present; // only beside a driver whose spawn asks it first (its own cfg)
mod drivers_bus;
mod drivers_ccid;
mod drivers_cdc_acm;
mod drivers_fido;
mod drivers_input;
mod drivers_native_display;
mod drivers_nic;
mod drivers_sdhci;
mod drivers_smbus;
mod drivers_spi;
mod drivers_storage;
mod drivers_ufs;
mod drivers_usb;
mod drivers_usb_companions;
mod drivers_usb_hosts;
mod drivers_usb_hub;
mod drivers_usb_mic;
mod drivers_usbnet;
mod drivers_uvc;
mod drivers_virtio;
mod drivers_virtio_display;
mod drivers_virtio_io;
mod drivers_wifi;
mod drives;
mod engine;
mod held;
mod held_list;
#[cfg(feature = "microkernel-input-probe")]
mod input_probe_fleet;
#[cfg(feature = "microkernel-setup-wizard")]
mod install_first;
mod late;
mod network;
#[cfg(not(feature = "microkernel-input-probe"))]
mod nox_probe;
mod nox_settle;
mod once;
mod open_rule;
mod orchestrator;
mod order;
mod payment;
mod platform_acpi;
mod services_audio;
mod usb_host;
mod user_files;
mod vm;
#[cfg(feature = "microkernel-setup-wizard")]
mod wizard_plan;
pub(super) use app_orchestrator::spawn_apps;
pub(super) use held::start_held;
#[cfg(feature = "microkernel-setup-wizard")]
pub(super) use install_first::spawn_installer_first;
#[cfg(any(feature = "microkernel-input-probe", not(feature = "microkernel-setup-wizard")))]
pub(super) use orchestrator::spawn_desktop;
pub(super) use orchestrator::spawn_late;
#[cfg(not(feature = "microkernel-setup-wizard"))]
pub(super) use orchestrator::spawn_market;
pub(super) use orchestrator::{
    spawn_core_after_ramfs, spawn_display_core, spawn_drivers, spawn_network, spawn_ramfs,
    spawn_vfs,
};
#[cfg(all(feature = "microkernel-setup-wizard", not(feature = "microkernel-input-probe")))]
pub(super) use wizard_plan::spawn_desktop;
#[cfg(feature = "microkernel-setup-wizard")]
pub(super) use wizard_plan::{spawn_market, spawn_post_wizard};
