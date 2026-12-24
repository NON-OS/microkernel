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

//! The box capsule's rule (userland/capsule_linux_box, which builds this
//! tree with the `box-only` feature): every run names its box first, and the
//! capsule starts nothing else, installs nothing and removes nothing. Pure,
//! so the host proofs hold it with the feature on and off.

/// Whether this build is the box capsule.
pub const ON: bool = cfg!(feature = "box-only");

/// Whether the words of a run, after the report's key, are refused: in the
/// box capsule, anything that does not open with `--box`.
pub fn refuses(box_only: bool, first: Option<&[u8]>) -> bool {
    box_only && first != Some(b"--box".as_slice())
}

/// What the box capsule says when it refuses a run.
pub const WHY: &[u8] = b"linux: a box run names its box first: --box <box> <program>\n";
