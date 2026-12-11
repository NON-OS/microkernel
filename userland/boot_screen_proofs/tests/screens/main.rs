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

//! The loader screens, drawn through the loader paint code on a host buffer
//! at every display mode a machine may latch. BOOT_SHOTS=dir also writes each
//! frame as PNG.

mod deflate;
mod dma;
mod golden;
mod ink;
mod kern;
mod ledger;
mod live;
mod look;
mod menu;
mod menu_contrast;
mod menu_frame;
mod menu_update;
mod modes;
mod motion;
mod png;
mod quiet;
mod refusal;
mod words;
