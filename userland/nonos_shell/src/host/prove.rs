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

//! What the host answers for `prove` and `verify`: a bundle proven on this
//! machine, and each statement a bundle holds as this machine checked it.

use alloc::vec::Vec;

/// What a host with no prover answers.
pub const NEEDS_TERMINAL: &[u8] = b"prove needs the Terminal";

/// The end of a machine proof.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proved {
    /// The bundle, its bytes as written.
    Bundle(Vec<u8>),
    /// The machine was asked and could not be proven: why, in words.
    Failed(Vec<u8>),
    /// The proof could not be run (no prover, no right to ask, one running).
    Refused(Vec<u8>),
}

/// How a statement stands once checked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    /// Its proof was checked here and holds.
    Proven,
    /// Carried in the bundle and shown, but no proof of it was checked.
    Reported,
    /// Its proof was checked here and does not hold.
    Failed,
}

/// One statement of a bundle: its name, how it stands, and what it says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Statement {
    pub name: Vec<u8>,
    pub standing: Standing,
    pub detail: Vec<u8>,
}

/// A bundle as this machine checked it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verified {
    Checked(Vec<Statement>),
    /// It could not be checked at all: why, in words.
    Unchecked(Vec<u8>),
}
