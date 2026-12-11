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

//! Tests of the Linux policy format, masks, syscall sets and lists.

mod args_frame_tests;
mod args_tests;
mod canonical_tests;
mod committed_tests;
mod decode_tests;
mod dests_allows_tests;
mod dests_check_tests;
mod dests_hash_tests;
mod dests_line_tests;
mod dests_name_tests;
mod dests_write;
mod guard_tests;
mod identity_tests;
mod ids_tests;
mod line_tests;
mod market_tests;
mod mask_tests;
mod refuse_tests;
mod sample;
mod serve_exec_tests;
mod serve_form_tests;
mod serve_pack_tests;
mod serve_refuse_tests;
mod set_order_tests;
mod set_tests;
#[cfg(feature = "vendor")]
mod vendor_tests;
mod vouch_tests;
mod with_tests;
