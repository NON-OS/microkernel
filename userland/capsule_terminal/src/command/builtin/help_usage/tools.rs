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
//! Usage of the programs run as tools: the Linux personality, and the
//! crates.io programs built for this system (`tool::TOOLS`).

pub(crate) const TOOLS: &[(&[u8], &[u8], &[u8])] = &[
    (
        b"linux",
        b"linux <program> [args...]",
        b"run a Linux program: a BusyBox built-in (sh, ls, dd, sleep...), or one in the store",
    ),
    (b"grex", b"grex <string>...", b"a regular expression that matches every string given"),
    (b"tokei", b"tokei [path...]", b"lines of code, comments and blanks, by language"),
    (b"pastel", b"pastel <command> [colour...]", b"colours: show, convert, mix and pick them"),
    (b"jsonxf", b"jsonxf [-m]", b"JSON from stdin pretty-printed, or minified with -m"),
    (b"csview", b"csview [file]", b"a CSV file drawn as a table"),
    (b"huniq", b"huniq", b"the lines of stdin, each once, in the order first seen"),
    (
        b"dotenv-linter",
        b"dotenv-linter [path...]",
        b"mistakes in .env files: duplicate, unordered or malformed keys",
    ),
    (b"rg", b"rg <pattern> <path>...", b"ripgrep: the lines of files that match a pattern"),
    (
        b"sd",
        b"sd [-F] [-p] <find> <replace> <file>...",
        b"text found and replaced in files, in place; -p shows the change and writes nothing",
    ),
    (
        b"libc-test",
        b"libc-test [resume]",
        b"the conformance suite of the C library, one line per test; resume goes on after the last",
    ),
    (
        b"cpython",
        b"cpython [script.py] [args...]",
        "CPython 3.14 on the NØNOS C library".as_bytes(),
    ),
    (b"agent", b"agent [--model TIER] <goal>", b"plan, write and test Python for a goal"),
    (b"wasm", b"wasm [--dir H[::G]]... module.wasm [args...]", b"run a WebAssembly module"),
    (b"test262", b"test262 [options]", b"QuickJS run-test262 over the test262 suite"),
    (b"libcxx-test", b"libcxx-test [resume]", b"the libc++ tests, one line per test"),
    (b"zig-test", b"zig-test", "seven Zig programs over the NØNOS C library".as_bytes()),
    (b"zig-std", b"zig-std [N | resume]", b"the Zig std test suite, one line per test"),
    (b"lua-test", b"lua-test [N | resume]", b"the Lua test suite, one line per file"),
    (b"ruby-test", b"ruby-test [N | resume]", b"the CRuby tests, one line per case"),
    (b"perl-test", b"perl-test [N | resume]", b"the Perl tests, one line per file"),
    (b"php-test", b"php-test [N | resume]", b"the PHP tests, one line per file"),
    (b"ocaml-test", b"ocaml-test [N | resume]", b"the OCaml tests, one line per file"),
    (b"erlang-test", b"erlang-test [N | resume]", b"the Erlang/OTP tests, one line per case"),
    (b"haskell-test", b"haskell-test [N | resume]", b"the GHC tests, one line per program"),
    (b"elixir-test", b"elixir-test [N | resume]", b"the Elixir tests, one line per file"),
    (b"r-test", b"r-test [N | resume]", b"the R tests, one file per run"),
    (b"swift-embedded-test", b"swift-embedded-test [N | resume]", b"the Embedded Swift tests"),
    (b"cc-test", b"cc-test [N | resume]", b"clang and ld.lld build and run C, one line per step"),
    (
        b"rustc-test",
        b"rustc-test [N | resume]",
        b"rustc and cargo build and run Rust, one line per step",
    ),
    (b"go-std", b"go-std [N | resume]", b"a batch of the Go std tests, one line per package"),
    (b"go-test", b"go-test [args...]", b"the go tool, its compiler started by name"),
    (
        b"java-test",
        b"java-test [kotlin] [N | resume]",
        b"the Java runtime tests, one line per case",
    ),
    (
        b"recon-probe",
        b"recon-probe --scope FILE [--esegui] [--conferma] [--json] TARGET...",
        b"probe HTTP targets a signed scope allows; a dry run unless --esegui",
    ),
];
