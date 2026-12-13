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

//! The holder token of LocalSign (ADR 0006, the sign page): made at the
//! spawn of a process installed to hold LocalSign, moved by value into the
//! `Start` beside its spec, and read once, by install, into the start
//! record (runner/install/tool_finish.rs). Never in a spec, a `static`, a
//! manifest or a process record. Its field is private and its constructors
//! are visible under `crate::userspace` alone, so no syscall handler, loader
//! or runner can make one; holder_tests pins each constructor to its call
//! sites.

use crate::security::local_build::holder_kind::HolderKind;

/// Proof that a spawn site of `crate::userspace` installs this process.
/// Neither `Clone`, `Copy` nor `Default`: one token, one start.
pub(crate) struct LocalSignHolder {
    kind: HolderKind,
}

impl LocalSignHolder {
    /// The install role of the Linux personality (capsule_linux/install.rs).
    pub(in crate::userspace) fn linux_install() -> Self {
        Self { kind: HolderKind::LinuxInstall }
    }

    /// The Terminal, at its boot spawn and at each window
    /// (capsule_terminal/spawn.rs).
    pub(in crate::userspace) fn terminal() -> Self {
        Self { kind: HolderKind::Terminal }
    }

    /// The std::process proof (capsule_spawn_proof/spawn.rs).
    pub(in crate::userspace) fn spawn_proof() -> Self {
        Self { kind: HolderKind::SpawnProof }
    }

    /// The spawn site this token was made at.
    pub(crate) fn kind(&self) -> HolderKind {
        self.kind
    }
}
