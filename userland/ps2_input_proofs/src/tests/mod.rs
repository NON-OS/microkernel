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

//! The bring-up against a modelled controller.

mod controller;
mod serving;
mod shared;

mod aux_failure_tests;
mod flap_tests;
mod frame_state_tests;
mod frame_tests;
mod held_key_tests;
mod key_drop_tests;
mod keyboard_tests;
mod keymap_tests;
mod keypad_tests;
mod led_tests;
mod lock_tests;
mod mouse_drop_tests;
mod mouse_queue_tests;
mod mouse_sync_tests;
mod mouse_tests;
mod packet_tests;
mod pause_tests;
mod polled_aux_tests;
mod presence_tests;
mod reinit_tests;
mod reset_tests;
mod ryzen_i8042_tests;
mod sequence_fallback_tests;
mod sequence_tests;
mod set2_tests;
mod silent_line_tests;
mod stream_sweep_tests;
mod sync_tests;
mod system_key_tests;
