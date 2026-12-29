// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Tool capsules are signed, STARK-attested crates.io utilities baked into the
//! kernel image from `userland/apps.list`. Each carries its ELF, NONOS-ID cert,
//! manifest, and STARK trailer; the spawner verifies all four under the baked
//! trust anchor before it runs. Tools run on demand through `run_named`, not at
//! boot: a command-line tool has nothing to do until it is invoked.

#[cfg(any(
    feature = "nonos-tool-registry",
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-agent"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-wasm"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-test262"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-libcxx-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-zig-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-zig-std"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-lua-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-ruby-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-perl-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-php-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-ocaml-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-java-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-erlang-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-cc-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-rustc-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-go-std"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-go-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-haskell-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-elixir-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-r-test"),
    all(feature = "nonos-dev-attest", feature = "nonos-capsule-swift-embedded-test")
))]
#[macro_use]
mod embed_macro;
#[cfg(feature = "nonos-tool-registry")]
mod apps;
mod beam_tests;
mod bound;
#[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-agent"))]
mod box_cap;
mod box_words;
mod compiled_tests;
mod dev_tools;
mod first_party;
mod lang_tests;
mod linux_box;
mod linux_terminal;
mod model_fetch;
mod registry;
pub(crate) mod release_strip;
mod run;
mod runs;
pub mod runs_rule;
mod spec;
#[cfg(all(
    feature = "nonos-dev-attest",
    any(
        feature = "nonos-capsule-cc-test",
        feature = "nonos-capsule-rustc-test",
        feature = "nonos-capsule-go-test"
    )
))]
mod start_caps;
mod tool_argv;

#[cfg(feature = "nonos-tool-selftest")]
pub use run::run_embedded_for_kernel;
pub use run::{embedded_elf, embedded_names, run_named};
pub use runs::{end_tool_runs_of, stdin_ended, stdin_fed, tool_run_gone};
