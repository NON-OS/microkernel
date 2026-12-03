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

#![no_std]
#![cfg_attr(not(feature = "std"), feature(alloc_error_handler))]
#![feature(abi_x86_interrupt)]
#![feature(c_variadic)]
#![feature(thread_local)]
#![feature(strict_provenance_lints)]
#![allow(unsafe_op_in_unsafe_fn)]
#![allow(unexpected_cfgs)]
#![allow(clippy::integer_division)]
#![allow(clippy::declare_interior_mutable_const)]
#![allow(clippy::not_unsafe_ptr_arg_deref)]

// x86_64 is the production release target. Any other architecture builds only
// with `nonos-arch-preview`; without it, the build is refused here so a release
// cannot ship another architecture by accident.
#[cfg(all(not(target_arch = "x86_64"), not(feature = "nonos-arch-preview")))]
compile_error!(
    "Developer Preview 1.0 ships only x86_64. Build aarch64/riscv64 with \
     --features nonos-arch-preview (QEMU bring-up, not a release target)."
);

#[cfg(all(feature = "nonos-production", feature = "nonos-attest-refusal-smoketest"))]
compile_error!(
    "nonos-attest-refusal-smoketest embeds deliberately broken capsules; it is a \
     test profile and never part of a production build."
);

// nonos-production is not enough to tell: every desktop profile carries it,
// and a development twin is that profile's kernel with nonos-dev-attest
// added. nonos-release marks the images the seal may seal for release.
#[cfg(all(feature = "nonos-release", feature = "nonos-dev-attest"))]
compile_error!(
    "nonos-dev-attest admits capsules on their path alone, without the STARK \
     proof; it is for development images and never part of a release build."
);

// A production kernel with nonos-dev-attest admits capsules on their path
// alone. Only the development twin pairs them, and it says so with
// nonos-dev-twin; any other pairing is a mistake and does not compile
// (NKA-2026-026).
#[cfg(all(
    feature = "nonos-production",
    feature = "nonos-dev-attest",
    not(feature = "nonos-dev-twin")
))]
compile_error!(
    "nonos-dev-attest beside nonos-production admits capsules without their STARK \
     proof; only the development twin pairs them, with nonos-dev-twin."
);

// The nsh/1 host ships in the server profile alone: a release or production
// kernel carries the nsh capsules only with nonos-server, which turns on both,
// and a development twin (nonos-dev-twin with nonos-dev-attest) may carry them
// for its tests.
// Every desktop profile refuses them at compile time.
#[cfg(all(
    any(
        feature = "nonos-release",
        all(
            feature = "nonos-production",
            not(all(feature = "nonos-dev-twin", feature = "nonos-dev-attest"))
        )
    ),
    not(feature = "nonos-server"),
    any(feature = "nonos-capsule-nsh-front", feature = "nonos-capsule-nsh-attest")
))]
compile_error!(
    "nsh.front and nsh.attest ship in the server profile alone: nsh.front listens on \
     TCP 2222, so a release kernel carries them only with nonos-server."
);

// nsh.front holds no host key and quotes nothing: it cannot serve without
// nsh.attest beside it.
#[cfg(all(feature = "nonos-capsule-nsh-front", not(feature = "nonos-capsule-nsh-attest")))]
compile_error!(
    "nsh.front signs and attests through nsh.attest, so it needs nonos-capsule-nsh-attest"
);

#[macro_use]
extern crate alloc;

#[cfg(not(feature = "std"))]
#[alloc_error_handler]
fn alloc_error_handler(layout: core::alloc::Layout) -> ! {
    entry::handle_oom(layout)
}

pub mod arch;
pub mod boot;
pub mod bus;
pub mod capabilities;
pub mod crypto;
pub mod drivers;
pub mod elf;
pub mod entry;
pub mod fs;
pub mod hardware;
pub mod interrupts;
pub mod ipc;
pub mod kernel_core;
pub mod log;
pub mod memory;
pub mod process;
pub mod sched;
pub mod security;
pub mod services;
pub mod smp;
pub mod sys;
pub mod syscall;
pub mod time;
pub mod usercopy;
pub mod userspace;
