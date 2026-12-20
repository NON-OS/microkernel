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

//! Where `nonos dev build` leaves what it makes, in the folder of the app, so
//! `nonos dev grant` and the runner find it: the program, the tag that
//! proves what it requires (the one it is started with), and the tag over
//! its ceiling, what it requires and what it may ask for (the one a grant is
//! checked against).

use alloc::string::String;

/// The folder below the app that a build writes into.
pub const OUT: &str = "out";

/// The program `name` builds to.
pub fn program(name: &str) -> String {
    alloc::format!("{OUT}/{name}")
}

/// The tag the program is started with: the tag of this machine over the program
/// and what it requires.
pub fn start_tag(name: &str) -> String {
    alloc::format!("{OUT}/{name}.tag")
}

/// The tag over the program and its ceiling, which a grant is checked
/// against and nothing is started with.
pub fn ceiling_tag(name: &str) -> String {
    alloc::format!("{OUT}/{name}.ceiling")
}

/// The digest of how the program was built, as recipe_file.rs writes it.
pub fn recipe(name: &str) -> String {
    alloc::format!("{OUT}/{name}.recipe")
}

/// The v5 trailer of the program and what it requires (nonos_dev_root), the
/// proof a second machine checks against the developer root beside it.
pub fn trailer(name: &str) -> String {
    alloc::format!("{OUT}/{name}.trailer")
}

/// The developer root that trailer folds to, 32 bytes.
pub fn root(name: &str) -> String {
    alloc::format!("{OUT}/{name}.root")
}

/// The receipt of the build (abi/receipt_chain.md), whose BLAKE3 a listing
/// names at proof anchor 3.
pub fn receipt(name: &str) -> String {
    alloc::format!("{OUT}/{name}.receipt")
}

/// The one-entry index a publish sealed, kept beside the receipt it names
/// so that another machine can be handed the listing and its three files.
pub fn listing(name: &str) -> String {
    alloc::format!("{OUT}/{name}.listing")
}
