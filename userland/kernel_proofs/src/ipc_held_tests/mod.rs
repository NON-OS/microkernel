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

//! The endpoints held to their services, and the gate a send straight into a
//! the inbox of the process must pass, run as the kernel runs them. On the old kernel
//! MkIpcSendToPid checked nothing and the driver of every card took any sender:
//! `a_send_by_pid_takes_the_network_gate` and `a_card_refuses_an_app` fail
//! there.

/// The ACPI service's own per-op policy, held to the kernel's list.
#[path = "../../../capsule_acpi/src/server/policy.rs"]
mod acpi_policy;
#[path = "../../../../src/services/registry/display_hints.rs"]
mod display_hints;
#[path = "../../../../src/services/registry/held.rs"]
pub(crate) mod held;
#[path = "../../../../src/services/registry/addressed.rs"]
mod registry_addressed;
// held_table.rs reaches the cards as its grandparent `nics`, as in the
// kernel: the one mount of nics.rs, lab_cards'.
use crate::lab_cards::nics;
// And the USB hosts as its grandparent `usb_hosts`.
#[path = "../../../../src/services/registry/usb_hosts.rs"]
mod usb_hosts;
// The rule of MkServeOne, with the SERVES table it mounts beside it.
#[path = "../../../../src/services/registry/serve_rule.rs"]
mod serve_rule;
// The rule of MkAppLaunch for a capsule SERVES lists.
#[path = "../../../../src/syscall/microkernel/app_launch_rule.rs"]
mod app_launch_rule;
// Named as app_launch.rs mounts it, so the file beside it reads it as there.
use app_launch_rule as rule;
#[path = "../../../../src/syscall/microkernel/app_install_read.rs"]
mod app_install_read;
// And the one word such a launch may give its run.
#[path = "../../../../src/syscall/microkernel/app_launch_word.rs"]
mod app_launch_word;
// The rule of each gate an addressed send passes, with the peer list and
// the capability rule it reads beside it, as in the kernel.
#[path = "../../../../src/services/registry/peers.rs"]
pub(super) mod peers;
#[path = "../../../../src/services/registry/send_rule.rs"]
mod send_rule;
use crate::service_policy::caps_admit;
// What each role of the Linux personality asks for beyond its floor.
#[path = "../../../../src/userspace/capsule_linux/roles.rs"]
mod linux_roles;

mod acpi_tests;
mod addressed;
mod air_gapped;
mod apple_hid_tests;
mod audio_server_tests;
mod bluetooth;
mod card_names;
mod card_readers;
mod cards;
mod ccid_tests;
mod cdc_acm_tests;
mod classified;
mod clients;
mod common;
mod devices;
mod display_names;
mod fido_tests;
mod foreign_fronts;
mod gates;
mod held_to;
mod host_band;
mod kept_home_keys;
mod names;
mod power_off;
mod radio_tests;
mod send_walk;
mod serve_launch;
mod serve_one;
mod serve_word;
mod single_client;
mod spi_hid_tests;
mod spi_tests;
mod usb_host_tests;
mod usb_mic_tests;
mod usb_spawn_tests;
mod uvc_tests;
mod vm_devices;
