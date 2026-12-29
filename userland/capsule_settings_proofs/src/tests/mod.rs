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

//! The proofs, one module each, over the panel's pure sources mounted at
//! the crate root.

mod access_page_tests;
mod battery_saving_tests;
mod card_text_break_tests;
mod card_text_tests;
mod edit_wipe_tests;
mod first_page_fuzz_tests;
mod fit_tests;
mod handoff_race_tests;
mod handoff_rig;
mod handoff_tests;
mod hydrate_report_tests;
mod hydrate_rig;
mod hydrate_server_tests;
mod hydrate_tests;
mod hydrate_waiting_tests;
mod interface_driver_tests;
mod interface_names_tests;
mod interface_rig;
mod interface_tests;
mod lid_note_tests;
mod net_poll_tests;
mod no_bt_audio_tests;
mod passphrase_said_tests;
mod paste_field_tests;
mod paste_rig;
mod paste_tests;
mod pending_tests;
mod power_tests;
mod qwen_tier_tests;
mod radio_switch_tests;
mod save_report_tests;
pub mod screens_tests;
mod section_tests;
mod security_tests;
mod slot_tests;
mod sound_note_tests;
pub mod station_tests;
mod station_words_tests;
mod text_format_tests;
mod text_rig;
mod text_tests;
mod tick_view_tests;
mod valbuf_wipe_tests;
mod wifi_cursor_tests;
mod wifi_key_tests;
mod wifi_security_note_tests;
mod wire_rig;
mod wire_ssid_tests;
mod wire_tests;
