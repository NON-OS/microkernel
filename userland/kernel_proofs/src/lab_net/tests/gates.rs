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

//! Where the gate is applied, and where the lab feature is refused.

use super::read;

#[test]
fn every_spawn_path_goes_through_the_gate() {
    let gate = read("src/kernel_core/process_spawn/capsule_spawn/runner/profile_gate.rs");
    assert!(gate.contains(
        "let caps = super::lab_net::spawn_lab_mask(caps, cfg!(feature = \"nonos-lab-raw-net\"));"
    ));
    // The one place every spawn path installs its caps, and the grant bound
    // beside it, both through the profile gate.
    let install =
        read("src/kernel_core/process_spawn/capsule_spawn/runner/install/install_caps.rs");
    let call =
        "let w = words(clear, caps_bits, envelope, member, super::super::profile_gate::caps);";
    assert!(install.contains(call));
    let words = read("src/security/local_build/sign_mask.rs");
    assert!(words.contains("let installed = profile(caps);"));
    assert!(words.contains("bound: profile(declared) | installed,"));
}

#[test]
fn the_raw_bits_are_never_ambient() {
    let ambient = read("src/process/core/table/ambient.rs");
    let forbidden = &ambient[ambient.find("const FORBIDDEN_AMBIENT").unwrap()..];
    let forbidden = &forbidden[..forbidden.find(';').unwrap()];
    assert!(forbidden.contains("Capability::RawNetInject.bit()"));
    assert!(forbidden.contains("Capability::RawNetCapture.bit()"));
}

#[test]
fn a_release_never_carries_the_lab_feature() {
    let lib = read("src/profile_guards.rs");
    assert!(lib.contains(
        "#[cfg(all(\n    feature = \"nonos-lab-raw-net\",\n    any(\n        feature = \"nonos-release\",\n        \
         all(feature = \"nonos-production\", not(feature = \"nonos-dev-attest\"))\n    )\n))]\ncompile_error!("
    ));
    let cargo = read("Cargo.toml");
    assert!(
        cargo.lines().any(|l| l == "nonos-lab-raw-net = []"),
        "a feature nothing else turns on"
    );
    // net.raw's alone pulls it in, so that capsule can never be in a release.
    let pulls: Vec<&str> = cargo
        .lines()
        .filter(|l| !l.starts_with('#') && l.contains("\"nonos-lab-raw-net\""))
        .collect();
    assert_eq!(pulls, ["nonos-capsule-net-raw           = [\"nonos-lab-raw-net\"]"]);
    // The one profile that turns it on is a development one, and the build
    // refuses it under any other loader.
    let config = read("tools/nix/config.nix");
    let lab = &config[config.find("    lab = {").expect("the lab profile")..];
    let lab = &lab[..lab.find("    };").unwrap()];
    assert!(lab.contains("\"nonos-capsule-net-raw\"") && lab.contains("loader = \"dev-qemu\";"));
    assert!(config.contains("assert lib.assertMsg (!(builtins.elem \"nonos-lab-raw-net\" enabled) || loader == \"dev-qemu\")"));
    assert_eq!(
        config.matches("nonos-capsule-net-raw").count(),
        1,
        "no other profile carries net.raw"
    );
}
