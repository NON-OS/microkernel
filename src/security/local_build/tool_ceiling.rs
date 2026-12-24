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

//! The caps a program of a toolchain bundle may ever hold (ADR 0024, the
//! bounds page). The bound a load asks of its parent waives every bit for a
//! parent with SpawnWindow, which the Terminal holds, so a start is held to
//! this word instead, on every kernel and with no feature.

use crate::capabilities::Capability;
use crate::process::core::AMBIENT_CAPS;

/// CoreExec, IPC, Memory, FileSystem and Crypto. No start rule covers the
/// rest (SpawnWindow, AppInstall, ForeignExec, ProcessSpawn, LocalSign,
/// Network), so a bundle program never holds one. The kernel build refuses
/// a start table whose manifest declares more (build_toolchain_starts_rule.rs).
pub const TOOLCHAIN_CEILING: u64 = Capability::CoreExec.bit()
    | Capability::IPC.bit()
    | Capability::Memory.bit()
    | Capability::FileSystem.bit()
    | Capability::Crypto.bit();

// Every process holds the ambient set whatever its mask, so a ceiling that
// left out one of its bits would promise what no mask can keep.
const _: () = assert!(AMBIENT_CAPS & !TOOLCHAIN_CEILING == 0);
