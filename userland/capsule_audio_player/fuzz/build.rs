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

//! The vendored minimp3, built for the host as the capsule builds it for
//! itself (the same defines, from minimp3.c), with the sanitizer and the
//! coverage the Rust side gets from cargo fuzz.

fn main() {
    let root = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let vendor = format!("{root}/../../../third_party/minimp3");
    cc::Build::new()
        .compiler("clang")
        .file(format!("{vendor}/minimp3.c"))
        .include(&vendor)
        .flag("-fsanitize=address,fuzzer-no-link")
        .flag("-fno-omit-frame-pointer")
        .opt_level(1)
        .debug(true)
        .warnings(false)
        .compile("minimp3_fuzz");
    println!("cargo:rerun-if-changed={vendor}/minimp3.c");
    println!("cargo:rerun-if-changed={vendor}/minimp3.h");
}
