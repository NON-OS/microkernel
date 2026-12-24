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

//! Minor 2 of the third review: the broker kill runs in a capsule of its
//! own, the stage reaper, the one development capsule that holds
//! `ProcessControl`; `spawn_proof` holds none, and only the make file of the
//! stage lane names the reaper: no store, image list or profile does.

const PROCESS_CONTROL: u64 = 1 << 25;

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR")))
        .unwrap_or_else(|_| panic!("{path}"))
}

/// Each `"key": "0x.."` of the catalogue entry that starts at `at`.
fn caps(entry: &str, key: &str) -> u64 {
    let at = entry.find(&format!("\"{key}\": \"0x")).unwrap_or_else(|| panic!("no {key}"));
    let hex = &entry[at + key.len() + 7..];
    u64::from_str_radix(&hex[..hex.find('"').expect("its end")], 16).expect("hex")
}

#[test]
fn of_the_development_capsules_the_reaper_alone_holds_process_control() {
    let catalogue = read("../../tools/nix/capsules.json");
    let entries: Vec<&str> = catalogue.split("\n  \"slug\": ").skip(1).collect();
    assert!(entries.len() > 100, "{} entries", entries.len());
    let holders: Vec<&str> = entries
        .iter()
        .filter(|e| e.contains("\"dev_only\": true"))
        .filter(|e| (caps(e, "required_caps") | caps(e, "optional_caps")) & PROCESS_CONTROL != 0)
        .map(|e| &e[..e.find(',').expect("the slug")])
        .collect();
    assert_eq!(holders, ["\"stage-reaper\""]);
    let proof = read("../../userland/capsule_spawn_proof/Capsule.mk");
    assert!(proof.contains("CAPSULE_OPTIONAL_CAPS      := 0x100208000124\n"));
    assert!(!read("../../src/userspace/capsule_spawn_proof/spawn.rs").contains("ProcessControl"));
    let reaper = read("../../src/userspace/capsule_stage_reaper/spawn.rs");
    assert!(reaper.contains("| Capability::ProcessControl.bit(),"));
}

#[test]
fn only_the_stage_lane_names_the_reaper_and_only_beside_the_staged_load() {
    let mut named = Vec::new();
    for dir in ["../../mk", "../../nonos-mk"] {
        for e in std::fs::read_dir(format!("{}/{dir}", env!("CARGO_MANIFEST_DIR"))).expect(dir) {
            let path = e.expect("an entry").path();
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            if text.contains("stage_reaper") || text.contains("stage-reaper") {
                named.push(path.file_name().expect("a name").to_string_lossy().into_owned());
            }
        }
    }
    assert_eq!(named, ["43-store-stage.mk"]);
    let stage = read("../../mk/43-store-stage.mk");
    assert!(!stage[stage.find("NONOS_STORE_STAGE_ENTRIES :=").expect("the entries")..]
        .contains("stage_reaper."));
    for list in
        ["../../tools/nix/store.json", "../../mk/41-store-launcher.mk", "../../mk/40-boot-disk.mk"]
    {
        assert!(!read(list).contains("stage_reaper"), "{list}");
    }
    let nix = read("../../tools/nix/config.nix");
    let (before, list) = nix.split_once("testOnlyFeatures = [").expect("testOnlyFeatures");
    let (list, after) = list.split_once("];").expect("testOnlyFeatures ends");
    assert!(list.contains("\"nonos-capsule-stage-reaper\""), "not refused beside release");
    assert!(
        !before.contains("stage-reaper") && !after.contains("stage-reaper"),
        "a profile names it"
    );
    let kernel = read("../../Cargo.toml");
    assert!(kernel.contains("nonos-capsule-stage-reaper = [\"nonos-staged-load\"]"));
    let userspace = read("../../src/userspace/mod.rs");
    assert!(userspace.contains(
        "#[cfg(feature = \"nonos-capsule-stage-reaper\")]\npub mod capsule_stage_reaper;"
    ));
}

const DEBUG: u64 = 1 << 8;

#[test]
fn the_reaper_holds_debug_where_the_kernel_grants_serial_debug() {
    let catalogue = read("../../tools/nix/capsules.json");
    let at = catalogue.find("\n  \"slug\": \"stage-reaper\"").expect("the reaper");
    let entry = catalogue[at + 1..].split("\n  \"slug\": ").next().expect("its keys");
    assert_eq!(caps(entry, "required_caps") & DEBUG, 0);
    assert_ne!(caps(entry, "optional_caps") & DEBUG, 0);
    let reaper = read("../../src/userspace/capsule_stage_reaper/spawn.rs");
    assert!(reaper.contains("| crate::capabilities::serial_debug_cap()\n"));
    assert!(!reaper.contains("Capability::Debug"));
    // Only a development image carries the reaper, and it keeps serial debug.
    assert!(read("../../tools/nix/image.nix").contains("dev && on \"nonos-capsule-stage-reaper\""));
    assert!(read("../../tools/nix/config.nix")
        .contains("if c.dev then lib.subtractLists debugFeatures p.drop else p.drop"));
}
