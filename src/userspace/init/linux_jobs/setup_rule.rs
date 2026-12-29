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

//! What setup's choice of the software this machine runs makes of an install
//! a served launch asked for. Held in kernel_proofs.

use super::stage::Stage;

/// The installer's exit when setup's "Installed software" step is at "Only
/// NONOS software" (install::Why::NOT_RUN in the personality).
pub(crate) const NOT_RUN: i32 = 39;

/// What setup's choice makes of an install that stopped on it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Setup {
    /// The last install stopped on setup's choice, which still holds: none
    /// is queued again until the person changes it.
    Refuses,
    /// It stopped on setup's choice, which the person has since changed:
    /// installed again at once, its failures forgotten.
    Changed,
    /// Setup's choice has no say in it.
    Silent,
}

pub(crate) fn setup_said(stage: Option<Stage>, allowed: bool) -> Setup {
    match stage {
        Some(Stage::Failed(NOT_RUN)) if allowed => Setup::Changed,
        Some(Stage::Failed(NOT_RUN)) => Setup::Refuses,
        _ => Setup::Silent,
    }
}
