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
//! The city state and how records change it.

mod caption;
mod city;
mod fold_engine;
mod fold_feed;
mod fold_machine;
mod fold_owner;
mod fold_said;
mod fold_verdicts;
mod fold_work;
mod landmarks;
pub mod layout;
mod meet;
mod parts;
mod proof_rows;
mod receipt_rows;
pub mod steps;
pub mod written;

pub use caption::caption;
pub use city::{City, PEERS_KEPT, SHIPS_KEPT, SPARKS_KEPT};
pub use fold_machine::ENGINE_STALE_MS;
pub use landmarks::*;
pub use parts::*;
pub use proof_rows::{digest_prefix, proof_rows, ProofRow};
pub mod work;
pub use receipt_rows::{admission_name, rows, sealed, Check, Checked, Row, LINK_NAMES};
