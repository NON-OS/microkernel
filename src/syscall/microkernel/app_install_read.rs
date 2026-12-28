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

//! Whose read of an install's stage MkAppInstallStatus answers, pure, by the
//! rule MkAppLaunch admits a launch by (app_launch_rule.rs). Held in
//! kernel_proofs (K.5).

use super::rule::{admit_launch, Launch};

/// Whether a caller may read where `listing`'s install stands: one that is
/// `free` (AppInstall) reads any, a capsule SERVES pairs with `listing`
/// reads that one, so a window can say what its core's install is doing,
/// and no one else reads any.
pub(crate) fn may_read(
    free: bool,
    owns: impl Fn(&str) -> bool,
    listing: &str,
    listings: &[(&str, &str)],
) -> bool {
    admit_launch(free, owns, listing, listings) != Launch::Refused
}
