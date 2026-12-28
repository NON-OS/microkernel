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

#![no_std]

#[cfg(all(feature = "dev-attest", feature = "standard"))]
compile_error!(
    "dev-attest takes a kernel trailer without its STARK proof; it belongs to \
     the development loader policy and never to standard or production."
);

extern crate alloc;

pub mod arch;
pub mod boot;
pub mod boot_entry;
pub mod bootmenu;
pub mod config;
pub mod console_in;
pub mod crypto;
pub mod display;
pub mod entropy;
pub mod firmware;
pub mod handoff;
pub mod hardware;
pub mod image_format;
pub mod kernel_verify;
pub mod loader;
pub mod log;
pub mod menu;
pub mod network;
pub mod paging;
pub mod safety;
pub mod security;
pub mod setup;
pub mod verify;
