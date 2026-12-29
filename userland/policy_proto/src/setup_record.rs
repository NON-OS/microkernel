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

//! What first-boot setup keeps when the person chose a mode that keeps state.
//!
//! Two files in the vfs store. The store overwrites a record only with one of
//! the same length, so each version's length is fixed. Setup writes the
//! answers first and the marker last, and the policy service restores the
//! answers only beside a marker, so a half-finished save restores nothing.

mod answers;
mod ask;
mod check;
mod consent;
mod era;
mod kept;
mod layout;
mod names;
mod older;
mod record;
mod refused;
mod rules;
mod store_wait;

pub use answers::Answers;
pub use ask::{asks_software, ASK_CLEARED, ASK_DIR, ASK_MARK, ASK_SOFTWARE_PATH};
pub use check::{check, check_record};
pub use consent::{asks_again, consent_token, CONSENT_LEN, CONSENT_PATH, CONSENT_STAGED_PATH};
pub use kept::{Host, Kept, Name, Tier};
pub use layout::{is_done, ANSWERS_LEN, ANSWERS_PATH, ANSWERS_V1_LEN, ANSWERS_V2_LEN};
pub use layout::{ANSWERS_V3_LEN, ANSWERS_V4_LEN, ANSWERS_V5_LEN};
pub use layout::{DONE, DONE_PATH, SETUP_DIR};
pub use record::Record;
pub use refused::Refused;
pub use rules::{host_ok, name_ok, tier_ok, HOST_MAX, NAME_MAX, TIER_MAX};
pub use store_wait::{Next, Store, StoreWait, LOADING_MS, SILENT_MS};
