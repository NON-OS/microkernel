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

// The flags that build the C freestanding, for a capsule triple or one of
// Rust's bare ones, for the architecture alone (build.rs).

use std::env;

pub fn flags(b: &mut cc::Build, bare: bool) {
    let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    b.compiler("clang").no_default_flags(true);
    b.flag(format!("--target={arch}-unknown-none"));
    b.flag("-ffreestanding").flag("-fno-builtin").flag("-fno-stack-protector");
    b.flag("-fPIC").flag("-O2").flag("-fwrapv");
    if arch == "x86_64" {
        b.flag("-mno-red-zone");
    }
    // The riscv64 capsule target is hard-float (+f,+d, lp64d). clang's bare
    // triple defaults to soft-float, and lld refuses to link the two ABIs.
    if arch == "riscv64" {
        b.flag("-march=rv64imafdc");
        b.flag("-mabi=lp64d");
    }
    // A bare target's C follows its Rust: Rust's aarch64 bare targets
    // keep every access aligned, and the soft-float ones (aarch64's
    // -softfloat, x86_64-unknown-none) use no FP or SIMD register, which
    // the C must not either, or it traps where nothing enabled them.
    if bare {
        let features = env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default();
        let has = |f: &str| features.split(',').any(|x| x == f);
        if arch == "aarch64" {
            b.flag("-mstrict-align");
        }
        if (arch == "aarch64" && !has("neon")) || (arch == "x86_64" && has("soft-float")) {
            b.flag("-mgeneral-regs-only");
        }
    }
}
