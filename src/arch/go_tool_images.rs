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

//! The compile, asm and link images of the Go port for the machine of this
//! kernel, as userland/nonos_go/build-tools.sh writes them. Each machine has
//! a pack of its own, so a kernel never carries the tools of another. The Go
//! port has no riscv64: a riscv64 kernel with go-test does not compile.
#![cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-go-test"))]

#[cfg(target_arch = "x86_64")]
pub(crate) const COMPILE_ASM_LINK: [&[u8]; 3] = [
    include_bytes!("../../target/upstream-go-test/pack/compile.elf"),
    include_bytes!("../../target/upstream-go-test/pack/asm.elf"),
    include_bytes!("../../target/upstream-go-test/pack/link.elf"),
];

/// A tool of the pack userland/capsule_go_test/Capsule.mk makes for aarch64,
/// by make alone: the Nix build makes the x86_64 pack and no other.
#[cfg(target_arch = "aarch64")]
macro_rules! arm64_tool {
    ($name:literal) => {
        include_bytes!(concat!("../../target/upstream-go-test-aarch64/pack/", $name, ".elf"))
    };
}

#[cfg(target_arch = "aarch64")]
pub(crate) const COMPILE_ASM_LINK: [&[u8]; 3] =
    [arm64_tool!("compile"), arm64_tool!("asm"), arm64_tool!("link")];
