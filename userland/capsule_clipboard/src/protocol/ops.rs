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

pub const OP_HEALTHCHECK: u16 = 0x0001;
pub const OP_COPY: u16 = 0x0002;
pub const OP_PASTE: u16 = 0x0003;
pub const OP_CLEAR: u16 = 0x0006;
/// How many times the clipboard has changed, and whether the caller made
/// the current entry; no content. Anyone may ask.
pub const OP_GENERATION: u16 = 0x0008;
/// Clear, but only the entry the caller copied, and only while it is still
/// the generation the caller names.
pub const OP_CLEAR_IF: u16 = 0x0009;

/*
 * 0x0004 and 0x0005 listed and recalled every past copy, and 0x0007 set the
 * idle clear's timeout, 0 turning it off. No client asked for any of them,
 * and the service answers any capsule holding IPC, so every past copy,
 * passwords among them, was any capsule's to read back and to keep past
 * the idle clear. They are retired: answered E_BAD_OP and never reused.
 */
pub const RETIRED_OPS: [u16; 3] = [0x0004, 0x0005, 0x0007];
