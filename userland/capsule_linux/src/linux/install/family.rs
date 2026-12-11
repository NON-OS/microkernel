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

//! Which distribution an install is for. A family is named, never inferred
//! from the package: `pacman:` and `deb:` say so, and a bare name is that of Alpine.
//! The name was split when the process started (`file::family::choose`).

use nonos_libc::slice::bytes::debug_line;

use super::apps::{wanted, Wanted};
use crate::linux::file::family::{chosen, Family};

/// `extras` are the extra packages of a market release (market/tail.rs), which
/// the closure of only an Alpine package takes: a tier, a tool or another family
/// refuses them.
pub fn install(pkg: &str, pin: &[u8; 32], extras: &[&str]) -> Result<(), super::Why> {
    let alpine = matches!(wanted(pkg), Wanted::Package) && chosen() == Family::Alpine;
    if !(extras.is_empty() || (alpine && super::tools::tool(pkg).is_none())) {
        return Err(super::Why::POLICY);
    }
    /*
     * A tier the personality ships is installed from the image, its model
     * brought as a dependency. A name in the tiers' namespace that is no
     * shipped tier is refused by name: a model is never looked up as a
     * package, where the index could only answer that nothing provides it.
     */
    match wanted(pkg) {
        Wanted::Tier(app) => return super::tier::install::install(app, pin),
        Wanted::UnknownTier => {
            let line = alloc::format!("[LINUX] {pkg}: no shipped Qwen tier has this name\n");
            let _ = debug_line(line.as_ref());
            return Err(super::Why::MODEL_UNKNOWN);
        }
        Wanted::Package => {}
    }
    /*
     * An in-tree tool the image does not carry: its content from the NONOS
     * package mirror, pinned by the market, into the tree of its family: those of Alpine,
     * where the stored tools are, or Debian for `linux.kali.nonos-<tool>`,
     * a glibc program with the Debian packages its content pins.
     */
    /*
     * The prebuilt image of an app, from the same mirror: its closure built
     * offline, so no index is read and nothing is resolved here.
     */
    if super::image::named::image(pkg).is_some() {
        return super::image::install(pkg, pin);
    }
    if let Some(tool) = super::tools::tool(pkg) {
        return super::tools_install::install(tool, pin);
    }
    match chosen() {
        Family::Pacman => super::pacman::install(pkg, pin),
        Family::Debian => super::deb::install(pkg, pin),
        Family::Alpine => super::run::install(pkg, pin, extras),
    }
}
