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
//! What `nonos dev build` sends to the run it starts, and what that run is.
//! The run is a Linux program in an `offline` box (docs/using/linux-box.md),
//! the toolchain on the packages drive at /pkg: the sources of the app arrive on
//! its stdin as one archive (tar.rs), it unpacks them in its own /tmp,
//! builds there with no network, sends the messages of the toolchain to stderr,
//! which the terminal shows, and writes the program alone to stdout, which
//! the terminal keeps (docs/architecture/developer-builds.md, A4.2).

use alloc::string::String;

use crate::lang::Language;
use crate::layout::OUT;
use crate::recipe::Recipe;

/// The most the sources may take: what the input of a program takes whole, less
/// the end of input after it.
pub const SOURCES_MAX: usize = (1 << 20) - 1;
/// Where the run unpacks and builds, in its own /tmp.
pub const WORK: &str = "/tmp/build";
/// Where the toolchain of the packages drive is.
pub const TOOLCHAIN_BIN: &str = "/pkg/bin";
/// The NONOS target, which the Rust template .cargo/config.toml names.
pub const TARGET: &str = "x86_64-nonos-user";

/// Whether the file at `path`, below the folder of the app, is sent to the build:
/// anything but what builds leave there, `out/` and `target/`.
pub fn is_source(path: &str) -> bool {
    let first = path.split('/').next().unwrap_or("");
    !path.is_empty() && first != OUT && first != "target"
}

/// Whether this machine builds an app in `language`; `nonos dev new` says
/// so when it does not, before any source is written for a build that
/// cannot run.
pub fn built_here(language: Language) -> bool {
    script(language, "a").is_some()
}

/// The line for an app in `language` that this machine does not build.
pub fn not_built_here(language: Language) -> String {
    alloc::format!("a {} app is not built on this machine yet; a rust one is", language.word())
}

/// The line the run says when the packages drive is not attached, so
/// `tool` is not in TOOLCHAIN_BIN: what is missing, and how to add it. It
/// holds no quote, so the shell takes it whole between single quotes.
pub fn no_toolchain(tool: &str) -> String {
    alloc::format!(
        "build: {tool} is not here: the Rust toolchain comes on a packages drive at /pkg, \
         and none is attached. Make one with tools/nonos-dev-image --rust-drive and boot \
         with it as the package drive (docs/using/build-an-app.md)"
    )
}

/// The shell the run executes for `language`, building the program `name`;
/// None for a language whose build makes no NONOS program here yet, or a
/// name that is not the manifest lower-case letters, digits and `-`.
pub fn script(language: Language, name: &str) -> Option<String> {
    let named = !name.is_empty()
        && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    let built = match language {
        Language::Rust if named => alloc::format!("target/{TARGET}/release/{name}"),
        _ => return None,
    };
    let recipe = Recipe::for_language(language, name);
    let mut env = String::new();
    for (k, v) in &recipe.env {
        env.push_str(&alloc::format!(" {k}={v}"));
    }
    let tool = recipe.argv.first().map_or("cargo", String::as_str);
    let missing = no_toolchain(tool);
    Some(alloc::format!(
        "set -e; [ -x {TOOLCHAIN_BIN}/{tool} ] || {{ echo '{missing}' 1>&2; exit 127; }}; \
         mkdir -p {WORK}; cd {WORK}; tar -xf -; \
         export PATH={TOOLCHAIN_BIN}:$PATH LD_LIBRARY_PATH=/pkg/lib CARGO_HOME=/tmp/cargo{env}; \
         {} 1>&2; cat {built}",
        recipe.argv.join(" ")
    ))
}
