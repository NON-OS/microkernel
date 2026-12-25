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

//! Whether the desktop is drawn with no graphics card: shown through the
//! firmware's framebuffer (GOP), or by the plain framebuffer driver, which
//! drives that same framebuffer with no device behind it. Either way the
//! processor composes every frame and copies it out, so a large screen is
//! slower; Settings says so (OUTPUT_ARRANGEMENT, arrange_wire.rs).

/// The service the plain framebuffer driver announces
/// (capsule_driver_bootfb, libc_firmware.rs).
pub const PLAIN_DRIVER: &str = "driver.bootfb0";

/// No graphics card: on GOP, or driven by the plain framebuffer driver.
pub fn plain_rule(gop: bool, driver: Option<&str>) -> bool {
    gop || driver == Some(PLAIN_DRIVER)
}
