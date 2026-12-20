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

//! A timed read of the disk, built only with the `throughput` feature, to
//! measure the rate this driver reaches on its own: no kernel client, no IPC,
//! one command in flight as the server runs them. The plan and its rate are
//! those of the NVMe driver, so the two drivers are measured the same way.

#[path = "../../../capsule_driver_nvme/src/throughput/plan.rs"]
mod plan;
mod run;
mod say;

pub use run::run;
