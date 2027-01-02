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

//! What the loader made of the proof of the kernel, one verdict that every
//! screen and the boot log show.

/// Set by trailer.rs where the check runs, never taken from how the loader
/// was built.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KernelProof {
    /// No trailer, or one that did not verify.
    #[default]
    Refused,
    /// The path to the root holds and no STARK was checked. Only a
    /// development loader takes a kernel on that.
    PathOnly,
    /// The path and the STARK both hold.
    Stark,
}

impl KernelProof {
    /// In kernel setup.
    pub const fn words(self) -> &'static [u8] {
        match self {
            Self::Refused => b"Not valid",
            Self::PathOnly => b"Path only, no STARK",
            Self::Stark => b"Valid",
        }
    }

    /// Whether a trailer is checked at all: a native path (v5) only by a
    /// development loader, a STARK trailer (v4) by every loader.
    pub const fn checks(native: bool, v4: bool, dev: bool) -> bool {
        if native {
            dev
        } else {
            v4
        }
    }

    /// What a checked trailer that verified is taken as.
    pub const fn verified(native: bool) -> Self {
        if native {
            Self::PathOnly
        } else {
            Self::Stark
        }
    }

    /// In `zk.proof` of the hand-off, as the kernel reads it
    /// (src/boot/handoff/types/proof_said.rs).
    pub const fn handed(self) -> u8 {
        match self {
            Self::Refused => 0,
            Self::Stark => 1,
            Self::PathOnly => 2,
        }
    }
}
