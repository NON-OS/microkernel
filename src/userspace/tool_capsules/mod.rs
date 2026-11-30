// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Tool capsules are signed, STARK-attested crates.io utilities baked into the
//! kernel image from `userland/apps.list`. Each carries its ELF, NONOS-ID cert,
//! manifest, and STARK trailer; the spawner verifies all four under the baked
//! trust anchor before it runs. Tools run on demand through `run_named`, not at
//! boot: a command-line tool has nothing to do until it is invoked.

#[cfg(feature = "nonos-tool-capsules")]
#[macro_use]
mod embed_macro;
mod bound;
mod linux_terminal;
mod model_fetch;
#[cfg(feature = "nonos-capsule-linux")]
mod net_box;
mod registry;
mod run;
mod spec;

#[cfg(feature = "nonos-tool-selftest")]
pub use run::run_embedded_for_kernel;
pub use run::{embedded_elf, run_named};
