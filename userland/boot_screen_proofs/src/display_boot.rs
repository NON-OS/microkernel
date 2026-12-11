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

//! The splash and refusal half of the display, as far as it draws without
//! the firmware.

#[path = "display_refusal.rs"]
pub mod refusal;

#[path = "../../../nonos-bootloader/src/display/boot/quiet.rs"]
pub mod quiet;

#[path = "stage.rs"]
pub mod stage;

#[path = "../../../nonos-bootloader/src/display/boot/ledger/mod.rs"]
pub mod ledger;
