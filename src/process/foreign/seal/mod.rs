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

//! The seal of a foreign family: the measured record of every call its
//! guests made, reserved before the first guest and closed after the last.

mod absorb;
mod end;
mod family;
mod family_calls;
mod family_new;
mod family_rows;
mod finish;
mod generation;
pub(crate) mod hist;
mod identity;
pub(crate) mod kind;
mod live;
pub(crate) mod meas;
mod measure_line;
mod nonce;
mod open;
mod park;
mod query;
pub(crate) mod record;
mod sealed;
mod snapshot;
mod sys_keep;
mod sys_note;
mod sys_read;
mod table;
pub(crate) mod trace;
mod vendor;
mod wipe;

pub(in crate::process::foreign) use absorb::answered;
pub(crate) use absorb::{abandon, measured, native};
pub(crate) use end::ended;
pub(crate) use open::{enrolled, reserve, started};
pub(in crate::process::foreign) use park::{park, refused_early};
pub(crate) use query::{generation, holds};
pub(crate) use sys_keep::{sys_seal_drop, sys_seal_peek};
pub(crate) use sys_note::sys_seal_note;
pub(crate) use sys_read::sys_seal_read;
pub(crate) use table::supervises_live;
