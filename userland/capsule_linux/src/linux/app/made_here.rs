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

//! Whether a program made in a box may run in that box. A compiler writes a
//! program into the folders of its own run, and no publisher and no install
//! vouched for it: a build runs what it builds (the build scripts of cargo,
//! a configure test, the program a person wrote), so the toolchain images
//! named in home_listings.rs may, and no other box. The person allowed the
//! image itself in setup ("Also software installed here"), as nothing else
//! vouches for its policy. What was made runs in the box that made it, and
//! that box holds no network, no window, no model and none of the person's
//! folders: it reaches no more than a script of the same box does. Pure, so
//! the host proofs hold it.

use nonos_linux_policy::mask::{
    grants, EXEC, FILES_HOME, FILES_USER, MODELS_RO, NET_ANON, NET_LISTEN_LO, SERVE_ONE, WAYLAND,
};

use super::home_listings::BUILDS;

/// What a box that runs what it made never holds.
const APART: u64 = NET_ANON | NET_LISTEN_LO | FILES_USER | MODELS_RO | WAYLAND | SERVE_ONE;

/// True for a run of a toolchain image, named by the `listing` its policy
/// carries or the `program` it starts, served `mask`. A program no listing
/// names, and a run held in a box of its own (`boxed`), runs proved
/// programs alone.
pub fn runs_what_it_makes(listing: &[u8; 32], program: &[u8; 32], mask: u64, boxed: bool) -> bool {
    let toolchain = BUILDS.iter().any(|(key, prog)| key == listing || prog == program);
    !boxed
        && *listing != [0; 32]
        && toolchain
        && grants(mask, FILES_HOME | EXEC)
        && mask & APART == 0
}
