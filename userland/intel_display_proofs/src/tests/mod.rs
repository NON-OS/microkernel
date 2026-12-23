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

//! The tests of the display driver, one module per path and feature.

mod aux_ch_fail_tests;
mod aux_ch_tests;
mod aux_sink;
mod backlight_tests;
mod brightness_tests;
mod brightness_wire_tests;
mod cdclk_tests;
mod confine;
mod cursor_tests;
mod ddb_tests;
mod ddc;
mod ddc_sink;
mod deaths;
mod dmc_tests;
mod dp;
mod dp_board;
mod dp_rig;
mod dpll_hdmi_tests;
mod dpll_tests;
mod edid_blob;
mod fault_tests;
mod flip_park_edge_tests;
mod flip_park_tests;
mod flip_tests;
mod gen12_tests;
mod gen7_5_tests;
mod gen8_tests;
mod ggtt_pick_tests;
mod ggtt_tests;
mod gmbus_tests;
mod hdmi_refusal_tests;
mod hdmi_tests;
mod ids_tests;
mod irq_regs_tests;
mod link_keep_tests;
mod mn_tests;
mod modeset_tests;
mod monitor_tests;
mod park_rig;
mod pcode_tests;
mod plane_refusal_tests;
mod plane_tests;
mod plane_window_tests;
mod plug;
mod port_limit_tests;
mod port_tests;
mod power_tests;
mod pps_tests;
mod restart;
mod route_tests;
mod scanout_refusal_tests;
mod scanout_tests;
mod sizes;
mod takeover_edge_tests;
mod takeover_tests;
mod timing_pick_tests;
mod timing_write_tests;
mod trans_func_tests;
mod turn_tests;
mod two_heads_tests;
mod two_rig;
mod vblank_tests;
mod wire;
mod wire_rig;
mod wire_sweep;
mod wm_tests;
