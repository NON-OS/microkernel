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

//! A platform GPIO controller found in the AML namespace by its _HID, with
//! its community windows and interrupt.

/// Community windows a GPIO controller record can carry: the broker record
/// has six bars and the sixth names the `_HID`, and no Intel PCH is known
/// to list more than five communities (recalled: unverified).
pub const GPIO_MAX_WINDOWS: usize = 5;

/// A platform GPIO controller (Intel pinctrl or AMD FCH GPIO) enumerated
/// from the ACPI namespace by its `_HID`. A touchpad's GpioInt names one of
/// these as its ResourceSource; the i2c driver reads the pin's level through
/// the community window it falls in.
#[derive(Debug, Clone, Copy)]
pub struct GpioController {
    /// The device's own ACPI NameSeg (for example `GPO0`), matched against the
    /// trailing NameSeg of a GpioInt ResourceSource to pair a pin with its
    /// community.
    pub name: [u8; 4],
    /// The firmware `_UID`, the stable community index on a multi-community
    /// platform. Zero when the device declares none.
    pub uid: u32,
    /// The community windows as (base, length), in `_CRS` order, when the
    /// firmware wrote them there.
    pub windows: [(u64, u64); GPIO_MAX_WINDOWS],
    pub window_count: usize,
    /// Sideband port ids of the communities, in the same order, for a PCH
    /// whose `_CRS` patches its windows in at run time from SBREG_BAR; none
    /// when the windows are static. Held by value, so the record owns no
    /// borrow and the extraction can take it.
    pub pids: [u8; GPIO_MAX_WINDOWS],
    pub pid_count: usize,
    /// The eight-byte `_HID` that matched.
    pub hid: [u8; 8],
    /// The controller's shared interrupt, from its `_CRS` Extended
    /// Interrupt descriptor.
    pub irq: Option<u32>,
}

impl GpioController {
    pub fn new(hid: [u8; 8]) -> Self {
        let windows = [(0, 0); GPIO_MAX_WINDOWS];
        let pids = [0; GPIO_MAX_WINDOWS];
        Self { name: [0; 4], uid: 0, windows, window_count: 0, pids, pid_count: 0, hid, irq: None }
    }

    /// Keep one window; false once the record is full.
    pub fn push_window(&mut self, base: u64, len: u64) -> bool {
        let Some(slot) = self.windows.get_mut(self.window_count) else { return false };
        *slot = (base, len);
        self.window_count += 1;
        true
    }

    /// Usable once a window is known, or can be computed from the sideband.
    pub fn is_valid(&self) -> bool {
        self.window_count > 0 || self.pid_count > 0
    }
}
