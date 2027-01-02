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

//! Liveness tick + cooperative yield. Each round walks the lifecycle
//! registry; capsules that exited are observed `Dead` on the next IPC.

#[cfg(feature = "microkernel-setup-wizard")]
mod after_install;
#[cfg(feature = "microkernel-setup-wizard")]
mod after_setup;
mod loop_impl;
mod park;
mod watch;
mod watch_rule;

pub(crate) use loop_impl::init_loop;
pub(crate) use watch::watch;
#[cfg(feature = "nonos-capsule-driver-apple-hid")]
pub(crate) use watch::{gave_up, watch_driver};
