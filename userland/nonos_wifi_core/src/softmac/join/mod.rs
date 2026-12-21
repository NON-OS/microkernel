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

//! Joining a network: the access point hunted for, the attempt driven
//! through authentication and association, and the outcome reported.

mod address;
mod announce;
mod attempt;
mod cached;
mod classify;
mod counters;
mod drive;
mod extra;
mod feed;
mod finish;
mod hunt;
mod joined;
mod joining;
mod listen;
mod report;
mod report_of;
mod request;
mod run;
mod send;
mod visit;
pub use attempt::JOIN_BUDGET_MS;
pub use cached::retry_with_sae;
pub(crate) use cached::{first_attempt, keep};
pub use classify::{classify, wrap_eapol, RxKind};
pub use counters::Counters;
pub use drive::drive;
pub use extra::Extra;
pub use hunt::hunt;
pub use joined::{JoinError, Joined};
pub use joining::Joining;
pub use report::{Outcome, Report};
pub use request::{parse_connect, ConnectRequest, FLAG_HIDDEN, FLAG_WPA3_ONLY};
pub use run::join;
pub use send::{RETX_AFTER_MS, RETX_SAE_AFTER_MS};
pub use visit::{Found, PROBE_RATES};
