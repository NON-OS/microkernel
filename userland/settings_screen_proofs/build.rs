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

//! The build facts the Updates page shows, fixed for the host, so a frame
//! never changes with the commit, the compiler or the machine it was drawn
//! on. The capsule's own build.rs gives the real ones on an image.

fn main() {
    println!("cargo:rustc-env=SETTINGS_GIT_SHA=0123456789ab");
    println!("cargo:rustc-env=SETTINGS_RUSTC=rustc 1.0.0-host");
    println!("cargo:rustc-env=SETTINGS_ARCH=x86_64 (host)");
    println!("cargo:rerun-if-changed=build.rs");
}
