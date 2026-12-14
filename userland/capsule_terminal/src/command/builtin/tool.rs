// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Run one of the baked, attested command-line tools (grex, tokei, csview, ...)
//! from the shell. The kernel spawns the tool parented to this terminal, which
//! drives it as any foreground program: its stdout into the block, keys to its
//! stdin, Ctrl-C to end it, and its own exit status. Adding a tool is one line
//! in `TOOLS`.

#[path = "tool_argv.rs"]
mod tool_argv;
#[path = "tool_box.rs"]
mod tool_box;
#[path = "tool_service.rs"]
mod tool_service;
#[path = "tool_spawn.rs"]
mod tool_spawn;

pub use tool_spawn::prepare;

/// The installed command-line tools: what you type, and the service it runs.
///
/// The typed name comes first because it need not be the service's: a tool
/// can keep the name its users have in their fingers without renaming its
/// capsule. Every service here is one `userland/apps.list` registers, but
/// `linux`, which the kernel runs itself (`tool.linux`), the first-party
/// tools the kernel's registry names itself (`recon-probe`), and the test
/// tools of a development image (src/userspace/tool_capsules/dev_tools.rs,
/// lang_tests.rs, beam_tests.rs and compiled_tests.rs);
/// terminal_line_proofs checks all four, so a name on this list always has a
/// program behind it in an image built with that program.
pub const TOOLS: &[(&[u8], &[u8])] = &[
    (b"grex", b"grex"),
    (b"dotenv-linter", b"dotenv-linter"),
    (b"pastel", b"pastel"),
    (b"jsonxf", b"jsonxf"),
    (b"tokei", b"tokei"),
    (b"huniq", b"huniq"),
    (b"csview", b"csview"),
    /* The C library's conformance suite (userland/nonos_musl/test). */
    (b"libc-test", b"libc-test"),
    /* CPython 3.14 on the NONOS C library (userland/nonos_cpython). */
    (b"cpython", b"cpython"),
    /* Development images only: the kernel registers these (dev_tools.rs,
     * lang_tests.rs, beam_tests.rs, compiled_tests.rs). */
    (b"wasm", b"wasm"),
    (b"test262", b"test262"),
    (b"libcxx-test", b"libcxx-test"),
    (b"zig-test", b"zig-test"),
    (b"zig-std", b"zig-std"),
    (b"lua-test", b"lua-test"),
    (b"ruby-test", b"ruby-test"),
    (b"perl-test", b"perl-test"),
    (b"php-test", b"php-test"),
    (b"ocaml-test", b"ocaml-test"),
    (b"java-test", b"java-test"),
    (b"erlang-test", b"erlang-test"),
    (b"cc-test", b"cc-test"),
    (b"rustc-test", b"rustc-test"),
    (b"go-std", b"go-std"),
    (b"go-test", b"go-test"),
    (b"haskell-test", b"haskell-test"),
    (b"elixir-test", b"elixir-test"),
    (b"r-test", b"r-test"),
    (b"swift-embedded-test", b"swift-embedded-test"),
    /* Not a crates.io tool: the Linux personality, running a Linux program. */
    (b"linux", b"linux"),
    /* First-party: the scope-checked HTTP probe, built from this tree. */
    (b"recon-probe", b"recon-probe"),
];

// `install` is absent for the same reason as `sd`: the builtin that installs
// from the market answers to the name first (jobs::classify).
// `sd` is deliberately absent. It runs from the vfs store through `STORE_TOOLS`
// in jobs::classify, which is checked before this table, so an entry here would
// never be reached and would read as a second answer to the same question.

/// The service a typed name runs, or `None` if no tool answers to it.
pub fn service_for(name: &[u8]) -> Option<&'static [u8]> {
    TOOLS.iter().find(|(typed, _)| *typed == name).map(|(_, service)| *service)
}

pub fn is_tool(name: &[u8]) -> bool {
    service_for(name).is_some()
}
