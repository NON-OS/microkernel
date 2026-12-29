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

//! The apps and tools the spawn sites of this kernel image declare,
//! with their namespaces, reserved as baked_names.rs says.

pub(crate) const APPS: &[(&str, &str)] = &[
    ("app.about", "systems.nonos.app.about"),
    ("app.audio_player", "systems.nonos.app.audio_player"),
    ("app.boot_splash", "systems.nonos.app.boot_splash"),
    ("app.browser", "systems.nonos.app.browser"),
    ("app.calculator", "systems.nonos.app.calculator"),
    ("app.city", "systems.nonos.app.city"),
    ("app.clock", "systems.nonos.app.clock"),
    ("app.file_manager", "systems.nonos.app.file_manager"),
    ("app.hello", "systems.nonos.app.hello"),
    ("app.image_viewer", "systems.nonos.image_viewer"),
    ("app.input_probe", "systems.nonos.app.input_probe"),
    ("app.input_proof", "systems.nonos.app.input_proof"),
    ("app.install", "systems.nonos.app.install"),
    ("app.linux", "systems.nonos.app.linux"),
    ("app.nonos_install", "systems.nonos.app.nonos_install"),
    ("app.nonos_wallet", "systems.nonos.app.nonos_wallet"),
    ("app.process_manager", "systems.nonos.app.process_manager"),
    ("app.prove.job", ""),
    ("app.settings", "systems.nonos.app.settings"),
    ("app.setup_wizard", "systems.nonos.app.setup_wizard"),
    // The SimpleX window, which the served endpoint of a Linux run is held to
    // (services/registry/serves.rs).
    ("app.simplex", "systems.nonos.app.simplex"),
    ("app.store", "systems.nonos.app.store"),
    ("app.terminal", "systems.nonos.app.terminal"),
    ("app.text_editor", "systems.nonos.app.text_editor"),
    ("app.video_player", "systems.nonos.app.video_player"),
    ("tool.cpython", "systems.nonos.tool.cpython"),
    ("tool.csview", "systems.nonos.tool.csview"),
    ("tool.dotenv-linter", "systems.nonos.tool.dotenv-linter"),
    ("tool.grex", "systems.nonos.tool.grex"),
    ("tool.huniq", "systems.nonos.tool.huniq"),
    ("tool.install", "systems.nonos.tool.install"),
    ("tool.jsonxf", "systems.nonos.tool.jsonxf"),
    ("tool.libc-test", "systems.nonos.tool.libc-test"),
    ("tool.linux", ""),
    ("tool.model-fetch", "systems.nonos.tool.model-fetch"),
    ("tool.pastel", "systems.nonos.tool.pastel"),
    ("tool.qwen", ""),
    ("tool.ripgrep", "systems.nonos.tool.ripgrep"),
    ("tool.sd", "systems.nonos.tool.sd"),
    ("tool.tokei", "systems.nonos.tool.tokei"),
];

/// The development tools a development kernel spawns with their feature
/// (src/userspace/tool_capsules/dev_tools.rs and, for the language test
/// programs, lang_tests.rs, beam_tests.rs and compiled_tests.rs), each under
/// the same cfg as its entry there, so a release kernel names none of them.
pub(crate) const DEV_APPS: &[(&str, &str)] = &[
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-agent"))]
    ("tool.agent", "systems.nonos.tool.agent"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-wasm"))]
    ("tool.wasm", "systems.nonos.tool.wasm"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-test262"))]
    ("tool.test262", "systems.nonos.tool.test262"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-libcxx-test"))]
    ("tool.libcxx-test", "systems.nonos.tool.libcxx-test"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-zig-test"))]
    ("tool.zig-test", "systems.nonos.tool.zig-test"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-zig-std"))]
    ("tool.zig-std", "systems.nonos.tool.zig-std"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-lua-test"))]
    ("tool.lua-test", "systems.nonos.tool.lua-test"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-ruby-test"))]
    ("tool.ruby-test", "systems.nonos.tool.ruby-test"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-perl-test"))]
    ("tool.perl-test", "systems.nonos.tool.perl-test"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-php-test"))]
    ("tool.php-test", "systems.nonos.tool.php-test"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-ocaml-test"))]
    ("tool.ocaml-test", "systems.nonos.tool.ocaml-test"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-java-test"))]
    ("tool.java-test", "systems.nonos.tool.java-test"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-erlang-test"))]
    ("tool.erlang-test", "systems.nonos.tool.erlang-test"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-cc-test"))]
    ("tool.cc-test", "systems.nonos.tool.cc-test"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-rustc-test"))]
    ("tool.rustc-test", "systems.nonos.tool.rustc-test"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-go-std"))]
    ("tool.go-std", "systems.nonos.tool.go-std"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-go-test"))]
    ("tool.go-test", "systems.nonos.tool.go-test"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-haskell-test"))]
    ("tool.haskell-test", "systems.nonos.tool.haskell-test"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-elixir-test"))]
    ("tool.elixir-test", "systems.nonos.tool.elixir-test"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-r-test"))]
    ("tool.r-test", "systems.nonos.tool.r-test"),
    #[cfg(all(feature = "nonos-dev-attest", feature = "nonos-capsule-swift-embedded-test"))]
    ("tool.swift-embedded-test", "systems.nonos.tool.swift-embedded-test"),
];
