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

//! The wallet drawn on the host at the size it asks for on each display
//! scale. WALLET_GOLDEN=update refreshes the comparison frames;
//! WALLET_ONLY=side_35 draws the screens so named at one size.

mod activity_states;
mod armed_states;
mod attest_state;
mod backup_states;
mod claim_states;
#[path = "../../../boot_screen_proofs/tests/screens/deflate.rs"]
mod deflate;
mod faults;
mod finish_states;
mod golden;
mod half;
mod hold_all;
mod hold_older;
mod hold_rules;
mod input;
mod notes_states;
mod older_pool;
mod once_rows;
mod pins;
#[path = "../../../setup_screen_proofs/tests/screens/png.rs"]
mod png;
mod pool_forms;
mod private_states;
mod publish_stops;
mod purchase;
mod receive_states;
mod remove_states;
mod restore_states;
#[cfg(feature = "dev-chain")]
mod row_walk;
mod scan_states;
mod scroll_rules;
mod send_keys;
mod send_states;
mod senders;
mod service_rows;
mod settings_states;
#[path = "../../../setup_screen_proofs/tests/screens/shot.rs"]
mod shot;
mod side_keys;
mod side_rules;
mod side_states;
mod sides;
mod views;
