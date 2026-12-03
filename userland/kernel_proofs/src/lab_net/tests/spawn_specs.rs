// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

use super::{RAW_NET, ROOT};

/// No capsule the kernel spawns asks for a raw bit but net.raw: not a spec
/// baked into the kernel, and not a capsule manifest in the tree. The gate
/// would withhold it outside a lab build anyway; this keeps another from
/// appearing unreviewed.
#[test]
fn no_spawn_spec_or_manifest_names_a_raw_bit() {
    let mut stack = vec![std::path::PathBuf::from(format!("{ROOT}/src"))];
    let mut specs = 0;
    while let Some(dir) = stack.pop() {
        for e in std::fs::read_dir(&dir).unwrap() {
            let path = e.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|x| x == "rs") {
                let src = std::fs::read_to_string(&path).unwrap();
                specs += src.matches("requested_caps:").count();
                let allowed = path.ends_with("capabilities/types/defs.rs")
                    || path.ends_with("capabilities/types/as_str.rs")
                    || path.ends_with("process/core/table/ambient.rs")
                    || path.ends_with("runner/lab_net.rs")
                    // net.raw itself, the one capsule meant to hold them.
                    || path.ends_with("userspace/capsule_net_raw/spawn.rs")
                    // and the lab probe that checks it, in the lab profile alone.
                    || path.ends_with("userspace/capsule_lab_probe/spawn.rs");
                if !allowed {
                    assert!(
                        !src.contains("RawNetInject") && !src.contains("RawNetCapture"),
                        "{}",
                        path.display()
                    );
                }
            }
        }
    }
    assert!(specs >= 100, "{specs} spawn specs read");
    let mut manifests = 0;
    for e in std::fs::read_dir(format!("{ROOT}/userland")).unwrap() {
        let mk = e.unwrap().path().join("Capsule.mk");
        let Ok(src) = std::fs::read_to_string(&mk) else { continue };
        for line in src.lines() {
            let Some((key, value)) = line.split_once(":=") else { continue };
            if !key.trim().ends_with("_CAPS") {
                continue;
            }
            let hex = value.trim().trim_start_matches("0x").replace('_', "");
            let Ok(mask) = u64::from_str_radix(&hex, 16) else { continue };
            if mk.ends_with("capsule_net_raw/Capsule.mk")
                || mk.ends_with("capsule_lab_probe/Capsule.mk")
            {
                let want = if key.trim() == "CAPSULE_REQUIRED_CAPS" { RAW_NET } else { 0 };
                assert_eq!(mask & RAW_NET, want, "both, and only as required: {line}");
                manifests += 1;
                continue;
            }
            assert_eq!(mask & RAW_NET, 0, "{}: {line}", mk.display());
            manifests += 1;
        }
    }
    assert!(manifests >= 100, "{manifests} manifest masks read");
}
