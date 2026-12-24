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

//! The words for the kept disk going away and coming back. The disk the
//! store is on is kept for the boot (kept.rs), so a removed one is never
//! traded for another: its driver answers each request as no disk (Dead)
//! until it is back. The person reading the console is told once when it
//! stops answering and once when it answers again. Pure, so kernel_proofs
//! holds it; gone_said.rs keeps the state and says the line.

/// The kept disk stopped answering.
pub const GONE: &str = "[BLOCK] the disk the store is on stopped answering: it was removed, or its driver stopped; what was being written to it may not be there";
/// The kept disk answered a request after it had stopped.
pub const BACK: &str = "[BLOCK] the disk the store is on answers again";

/// How a request to the kept disk ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Answered,
    /// No disk there (BlockDeviceError::Dead).
    NoDisk,
    /// Any other error: the disk answered, or may have; it says nothing.
    Other,
}

/// Whether the disk is gone after `outcome`, given `was_gone`, and the line
/// the change calls for: none when nothing changed.
pub const fn line(was_gone: bool, outcome: Outcome) -> (bool, Option<&'static str>) {
    match (was_gone, outcome) {
        (false, Outcome::NoDisk) => (true, Some(GONE)),
        (true, Outcome::Answered) => (false, Some(BACK)),
        (was, _) => (was, None),
    }
}
