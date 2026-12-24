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

//! The service on port 4530, and the SCI served between requests.

mod brightness;
pub(crate) mod caller;
mod holder;
mod inventory;
mod lpit_wire;
mod notify;
mod policy;
mod power_wire;
pub(crate) mod protocol;
mod radio_wire;
mod reply;
mod run;
mod sci;
mod sci_parts;
mod smbios_wire;
pub(crate) mod storm_words;
mod thermal_wire;
mod typec_wire;

pub use run::run;
