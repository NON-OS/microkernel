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
//! The rules' capability bits are the kernel's, and the ceiling is what
//! every process inherits plus FileSystem (rules.rs).

use super::rules::{
    CORE_EXEC, DEBUG, FILE_SYSTEM, IPC, LOCAL_CEILING, LOCAL_SIGN, MEMORY, NETWORK, PROCESS_SPAWN,
};
use crate::capabilities::Capability as C;

#[test]
fn the_rules_bits_are_the_kernels_and_the_ceiling_is_ambient_and_files() {
    let pairs = [
        (CORE_EXEC, C::CoreExec),
        (NETWORK, C::Network),
        (IPC, C::IPC),
        (MEMORY, C::Memory),
        (FILE_SYSTEM, C::FileSystem),
        (DEBUG, C::Debug),
        (LOCAL_SIGN, C::LocalSign),
        (PROCESS_SPAWN, C::ProcessSpawn),
    ];
    for (bit, cap) in pairs {
        assert_eq!(bit, cap.bit(), "{cap:?}");
    }
    let ambient = C::CoreExec.bit() | C::IPC.bit() | C::Memory.bit();
    assert_eq!(LOCAL_CEILING, ambient | C::FileSystem.bit());
}
