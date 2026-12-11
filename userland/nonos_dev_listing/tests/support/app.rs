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
//! The Agora listing of an app built with `nonos dev`: its entry and
//! The app every listing test publishes: the Rust template manifest and a
//! stand-in program.

use nonos_dev_listing::Built;

pub const MANIFEST: &[u8] = include_bytes!("../../../nonos_dev/templates/rust/app.manifest");
pub const PROGRAM: &[u8] = b"\x7fELF a program nonos dev build wrote";
pub const TAG: &[u8] = b"the start tag of this machine";
pub const TRAILER: &[u8] = b"the v5 trailer of the program";
pub const ROOT: [u8; 32] = [5; 32];
pub const RECEIPT: &[u8] = b"NONOSRCP the receipt of the build";

pub fn built(m: &nonos_dev::Manifest) -> Built<'_> {
    Built {
        manifest: m,
        manifest_bytes: MANIFEST,
        program: PROGRAM,
        recipe: [7; 32],
        tag: TAG,
        trailer: TRAILER,
        root: ROOT,
        receipt: RECEIPT,
        publisher_name: "this machine",
        description: "a first app",
    }
}
