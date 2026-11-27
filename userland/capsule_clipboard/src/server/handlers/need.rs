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


use crate::protocol::{OP_CLEAR, OP_COPY, OP_PASTE};

/*
 * The clipboard answers any capsule holding IPC. What is in it is what the
 * person copied, a password or a wallet's words as often as not, and what
 * they paste next is what lands in the field in front of them. So the
 * three ops that read or change it are served only to the app the person
 * is working in, the one holding keyboard focus, or to the desktop shell:
 * a capsule in the background can neither read the entry nor swap it for
 * an address of its own. OP_CLEAR_IF is held to the entry's own copier
 * instead (clear_if.rs); the health check and the generation tell nothing
 * of the content.
 */
/// Whether `op` is served only to the caller at hand.
pub fn needs_hand(op: u16) -> bool {
    op == OP_COPY || op == OP_PASTE || op == OP_CLEAR
}
