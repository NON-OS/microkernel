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
mod pnp;
mod ports;
mod status;
pub use pnp::{PNP_DEVICE_PS2_AUX, PNP_DEVICE_PS2_KBD, PNP_VENDOR_PS2_AUX, PNP_VENDOR_PS2_KBD};
pub use ports::{
    CONFIG_AUX_DISABLE, CONFIG_IRQ1, CONFIG_IRQ12, CONFIG_KBD_DISABLE, CONFIG_XLATE,
    CTL_DISABLE_AUX, CTL_DISABLE_KBD, CTL_ENABLE_AUX, CTL_ENABLE_KBD, CTL_READ_CONFIG,
    CTL_WRITE_AUX, CTL_WRITE_CONFIG, DATA_OFFSET, INTELLIMOUSE_ID, KBD_BAT_OK, KBD_ENABLE_SCANNING,
    KBD_GET_ID, KBD_RESET, KBD_SET_LEDS, MOUSE_ACK, MOUSE_ENABLE_REPORTING, MOUSE_GET_DEVICE_ID,
    MOUSE_SET_DEFAULTS, MOUSE_SET_SAMPLE_RATE, STATUS_OFFSET,
};
pub use status::{
    STATUS_AUX_DATA, STATUS_INPUT_FULL, STATUS_OUTPUT_FULL, STATUS_PARITY, STATUS_TIMEOUT,
};
