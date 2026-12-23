// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

use crate::config::load_bootloader_config;
use crate::display::gop::report_gop_handle;
use crate::display::{
    init_gop, open_boot_screen, report_gop_mode, update_stage, StageStatus, STAGE_UEFI,
};
use crate::firmware::detect_firmware_quirks;
use crate::log::logger::{init_logger, log_info};
use uefi::prelude::*;

pub struct UefiInitResult {
    pub gop_available: bool,
}

pub fn run_uefi_init(st: &mut SystemTable<Boot>) -> UefiInitResult {
    let gop_available = init_gop(st);
    crate::display::gop::change::note_first();
    crate::display::look::set_look(crate::boot_entry::look(st.runtime_services()));
    init_logger(st);
    log_info("boot", "UEFI services initialized");
    report_gop_mode();
    report_gop_handle();
    let _config = load_bootloader_config(st);
    let _quirks = detect_firmware_quirks(st);
    log_info("firmware", "detected firmware quirks");
    crate::setup::early(st);
    crate::bootmenu::plan(st);
    crate::display::boot::ledger::calibrate(|us| {
        st.boot_services().stall(us);
    });
    open_boot_screen();
    update_stage(STAGE_UEFI, StageStatus::Success);
    UefiInitResult { gop_available }
}
