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

//! SBI extension discovery: the `Extension` ids, `SbiCapabilities` and
//! `has_*` probes for timer, IPI, RFENCE, HSM, SRST, PMU, DBCN and SUSP.

mod capabilities;
mod extension;
mod query;

pub use capabilities::SbiCapabilities;
pub use extension::Extension;
pub use query::{
    has_dbcn, has_hsm, has_ipi, has_pmu, has_rfence, has_srst, has_susp, has_timer, probe_extension,
};
