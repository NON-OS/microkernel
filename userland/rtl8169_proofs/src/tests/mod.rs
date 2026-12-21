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

//! The bring-up against a modelled part.

mod memory;
mod model;
mod model_fifo;
mod order;
mod probe;
mod serve;

mod bring_up_tests;
mod bus_master_tests;
mod cfg_tests;
mod command_word_tests;
mod cplus_tests;
mod decode_tests;
mod detect_ext_tests;
mod detect_tests;
mod dma_grant_tests;
mod finish_tests;
mod g_init_tests;
mod g_start_tests;
mod id_tests;
mod init_8125_tests;
mod link_log_tests;
mod link_tests;
mod mac_tests;
mod model_eri;
mod predecessor_tests;
mod quiesce_tests;
mod regmap_path_tests;
mod regmap_tests;
mod reset_clock_tests;
mod reset_tests;
mod ring_tests;
mod runner_tests;
mod rx_error_tests;
mod rx_handler_tests;
mod rx_tests;
mod sequence_tests;
mod start_8125_tests;
mod start_tests;
mod suspend_tests;
mod tx_bound_tests;
mod tx_handler_tests;
mod tx_hang_fail_tests;
mod tx_hang_mac_tests;
mod tx_hang_tests;
mod version_tests;
mod xid_tests;
mod xid_vector_tests;
