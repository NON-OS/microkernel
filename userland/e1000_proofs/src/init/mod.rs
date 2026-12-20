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

//! The driver's bring-up files, each named here so the tests can drive one
//! step at a time as well as the whole sequence.

#[path = "../../../capsule_driver_e1000/src/init/finish.rs"]
mod finish;
#[path = "../../../capsule_driver_e1000/src/init/hold.rs"]
mod hold;
#[path = "../../../capsule_driver_e1000/src/init/link_up.rs"]
mod link_up;
#[path = "../../../capsule_driver_e1000/src/init/mac_filter.rs"]
mod mac_filter;
#[path = "../../../capsule_driver_e1000/src/init/reset.rs"]
mod reset;
#[path = "../../../capsule_driver_e1000/src/init/reset_part.rs"]
mod reset_part;
#[path = "../../../capsule_driver_e1000/src/init/run.rs"]
mod run;
#[path = "../../../capsule_driver_e1000/src/init/rx_setup.rs"]
mod rx_setup;
#[path = "../../../capsule_driver_e1000/src/init/start.rs"]
mod start;
#[path = "../../../capsule_driver_e1000/src/init/station_address.rs"]
mod station_address;
#[path = "../../../capsule_driver_e1000/src/init/suspend.rs"]
mod suspend;
#[path = "../../../capsule_driver_e1000/src/init/tx_setup.rs"]
mod tx_setup;

pub use finish::finish;
pub use hold::{hold_ms, until};
pub use mac_filter::program as mac_program;
pub use reset::run as reset_run;
pub use reset_part::run as reset_part;
pub use run::bring_up;
pub use rx_setup::program as rx_program;
pub use station_address::draw;
pub use suspend::{resume, suspend};
pub use tx_setup::program as tx_program;
