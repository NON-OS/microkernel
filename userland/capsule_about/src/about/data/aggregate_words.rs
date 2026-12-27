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

//! The words of the row of the System section that says whether the kernel
//! proved every program manifest it carries at once, before init (the boot
//! aggregate, src/security/boot_aggregate). An image built with make image
//! has no such check, and says so here rather than leave the row out.

use super::machine::Aggregate;

/// (what the row says, whether it needs a look).
pub fn aggregate(said: Option<Aggregate>) -> (&'static str, bool) {
    match said {
        Some(Aggregate::Proved { release_root: true }) => {
            ("Every program proved at boot, under the signed release root", false)
        }
        Some(Aggregate::Proved { release_root: false }) => {
            ("Every program proved at boot, under a development root in the kernel", false)
        }
        Some(Aggregate::NotBuiltIn) => (
            "Not checked: this kernel is not a release and was built without the check; \
             each program is still checked when it starts",
            true,
        ),
        Some(Aggregate::NotYet) => ("Not checked yet", true),
        Some(Aggregate::Refused(_)) => ("Refused", true),
        None => ("Not readable", true),
    }
}
