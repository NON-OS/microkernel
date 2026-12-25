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

//! The ACPI paths compile the same bounds in every profile. The host proofs
//! mount the kernel's ACPI and SMP-probe files with no features, so every
//! check they hold is the one the full-GUI profile builds too, as long as
//! no check sits behind a feature. This walks those trees and finds every
//! feature switch in them: there are seven, none around a bound or a check,
//! and the full-GUI profile turns on both features they name.

use std::fs;
use std::path::{Path, PathBuf};

/// Where the kernel's ACPI and SMP-probe code lives, from this crate.
const TREES: [&str; 5] = [
    "src/arch/x86_64/acpi",
    "src/hardware/broker/acpi",
    "src/syscall/microkernel/acpi",
    "src/smp/topology/detection",
    "src/hardware/boot_census",
];

/// Each switch there is: the file, the feature, and what it gates.
const KNOWN: [(&str, &str); 7] = [
    ("src/arch/x86_64/acpi/parser/other/dmar.rs", "nonos-arch-iommu"),
    ("src/arch/x86_64/acpi/parser/other/unit_base_env.rs", "nonos-arch-iommu"),
    ("src/arch/x86_64/acpi/parser/other/unit_base_env.rs", "nonos-arch-iommu"),
    ("src/arch/x86_64/acpi/power_button/gate.rs", "nonos-capsule-acpi"),
    ("src/arch/x86_64/acpi/power_button/gate.rs", "nonos-capsule-acpi"),
    ("src/hardware/boot_census/gather.rs", "nonos-capsule-acpi"),
    ("src/hardware/boot_census/gather.rs", "nonos-capsule-acpi"),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in fs::read_dir(dir).expect("a kernel tree").flatten() {
        let p = e.path();
        if p.is_dir() {
            files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// Every `cfg(... feature = "x" ...)` line, as (file, feature).
fn switches() -> Vec<(String, String)> {
    let root = root();
    let mut all = Vec::new();
    for t in TREES {
        files(&root.join(t), &mut all);
    }
    all.sort();
    let mut found = Vec::new();
    for p in all {
        let text = fs::read_to_string(&p).expect("readable");
        let name = p.strip_prefix(&root).unwrap().to_string_lossy().replace('\\', "/");
        for line in text.lines().filter(|l| l.contains("cfg(") && l.contains("feature")) {
            let at = line.find("feature = \"").expect("a feature name") + 11;
            let feat = &line[at..at + line[at..].find('"').unwrap()];
            found.push((name.clone(), feat.to_string()));
        }
    }
    found
}

#[test]
fn the_acpi_paths_hold_only_the_seven_known_feature_switches() {
    let found = switches();
    let known: Vec<(String, String)> =
        KNOWN.iter().map(|(f, x)| (f.to_string(), x.to_string())).collect();
    assert_eq!(found, known, "a new switch: check it gates no bound, then list it");
}

/// What each switch gates: whether the ACPI capsule lives, for the census
/// and for who reads the button, the
/// IOMMU marked present, and an assertion that the IOMMU's window sizes are
/// the ones the base check uses, with its import. No refusal, bound or
/// length sits under any of them.
#[test]
fn no_switch_gates_a_bound_or_a_check() {
    let root = root();
    let gate = fs::read_to_string(root.join("src/arch/x86_64/acpi/power_button/gate.rs")).unwrap();
    assert!(gate.contains("#[cfg(feature = \"nonos-capsule-acpi\")]\n    let alive ="));
    assert!(gate.contains("#[cfg(not(feature = \"nonos-capsule-acpi\"))]\n    let alive = 0;"));
    let census = fs::read_to_string(root.join("src/hardware/boot_census/gather.rs")).unwrap();
    assert!(census.contains(
        "#[cfg(feature = \"nonos-capsule-acpi\")]\nfn acpi_capsule() -> bool {\n    crate::userspace::capsule_acpi::shared_state().is_alive()\n}"
    ));
    assert!(census.contains(
        "#[cfg(not(feature = \"nonos-capsule-acpi\"))]\nfn acpi_capsule() -> bool {\n    false\n}"
    ));
    let dmar = fs::read_to_string(root.join("src/arch/x86_64/acpi/parser/other/dmar.rs")).unwrap();
    let after = &dmar[dmar.find("#[cfg(feature = \"nonos-arch-iommu\")]").unwrap()..];
    assert!(
        after.lines().nth(1).unwrap().trim()
            == "crate::arch::x86_64::iommu::globals::set_present();"
    );
    let env = root.join("src/arch/x86_64/acpi/parser/other/unit_base_env.rs");
    let env = fs::read_to_string(env).unwrap();
    for (i, _) in env.match_indices("#[cfg(feature = \"nonos-arch-iommu\")]") {
        let next = env[i..].lines().nth(1).unwrap().trim();
        assert!(next.starts_with("use ") || next == "const _: () = {", "{next}");
    }
}

/// The full-GUI profile turns both features on, so the code under each
/// switch is in it; the tests above hold that none of it is a check.
#[test]
fn the_full_gui_profile_turns_on_both_features_the_switches_name() {
    let toml = fs::read_to_string(root().join("Cargo.toml")).unwrap();
    let list = |name: &str| -> Vec<String> {
        let at = toml.find(&format!("\n{name} = [")).unwrap_or_else(|| panic!("{name}"));
        let body = &toml[at..at + toml[at..].find(']').unwrap()];
        body.split('"').skip(1).step_by(2).map(str::to_string).collect()
    };
    let mut on = vec!["microkernel-full-gui".to_string()];
    let mut i = 0;
    while i < on.len() {
        let f = on[i].clone();
        if toml.contains(&format!("\n{f} = [")) {
            for g in list(&f) {
                if !g.contains('/') && !on.contains(&g) {
                    on.push(g);
                }
            }
        }
        i += 1;
    }
    for f in ["nonos-capsule-acpi", "nonos-arch-iommu"] {
        assert!(on.contains(&f.to_string()), "{f} in the full-GUI profile");
    }
}
