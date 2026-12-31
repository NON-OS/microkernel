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
//! the names of capsule_tide, its stats line and its heap sizes, held to what
//! the data volume accepts, what the event log reads and what the machine
//! has; the blocks its direct reads cover and check; and which requests
//! it serves a fitted model; the heap and the keeping of each class; and
//! the read of the image of a sleeping session.

#![cfg(test)]

extern crate alloc;

#[path = "../../capsule_tide/src/direct/blocks.rs"]
mod blocks;
#[path = "../../capsule_tide/src/direct/checked.rs"]
mod checked;
#[path = "../../capsule_tide/src/drive/model.rs"]
mod drive_model;
#[path = "../../capsule_tide/src/fitted/rule.rs"]
mod fitted_rule;
#[path = "../../capsule_tide/src/hwcap_words.rs"]
mod hwcap_words;
#[cfg(test)]
mod hwcap_words_tests;
#[path = "../../capsule_tide/src/host/keep.rs"]
mod keep;
#[path = "../../capsule_tide/src/direct/ready.rs"]
mod ready;
#[path = "../../capsule_tide/src/shares.rs"]
mod shares;
#[path = "../../capsule_tide/src/sizing.rs"]
mod sizing;
#[path = "../../capsule_tide/src/direct/source.rs"]
mod source;
#[path = "../../capsule_tide/src/text.rs"]
mod text;
#[path = "../../capsule_tide/src/vault/read.rs"]
mod vault_read;
#[path = "../../capsule_tide/src/host/weights.rs"]
mod weights;

mod back_order_tests;
mod crew_bed;
mod crew_gate;
mod crew_late_tests;
mod crew_tally_tests;
mod crew_tests;
mod crew_tune_rest_tests;
mod crew_tune_tests;
mod crew_wake_tests;
mod direct_checked_tests;
mod direct_checked_tick_tests;
mod direct_ready_tests;
mod direct_tests;
mod drive_refused_tests;
mod drive_tests;
mod fitted_tests;
mod offline_tests;
mod tests;
mod tier_tests;
mod tune_tests;
mod vault_read_tests;
mod weights_tests;
