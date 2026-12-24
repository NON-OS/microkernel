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

//! The box holds the rights its own manifest grants and no more: the guest
//! made and answered, the store and its private folders, getrandom. Never
//! Network, StoreWrite, LocalSign, StreamImport or a window; its one peer
//! is the store. Only a caller holding ProcessSpawn starts it, and only a
//! build that names the box knows the tool at all.

const MK: &str = include_str!("../../../capsule_linux_box/Capsule.mk");
const SPAWN: &str = include_str!("../../../../src/userspace/capsule_linux_box/spawn.rs");
const TOOL: &str = include_str!("../../../../src/userspace/tool_capsules/linux_box.rs");
const RUN: &str = include_str!("../../../../src/userspace/tool_capsules/run.rs");
const BOUND: &str = include_str!("../../../../src/userspace/tool_capsules/bound.rs");

const CORE_EXEC: u64 = 1;
const NETWORK: u64 = 1 << 2;
const IPC: u64 = 1 << 3;
const MEMORY: u64 = 1 << 4;
const CRYPTO: u64 = 1 << 5;
const FILE_SYSTEM: u64 = 1 << 6;
const DEBUG: u64 = 1 << 8;
const GFX_QUERY: u64 = 1 << 11;
const GFX_CREATE: u64 = 1 << 12;
const STORE_WRITE: u64 = 1 << 26;
const FOREIGN_EXEC: u64 = 1 << 32;
const LOCAL_SIGN: u64 = 1 << 33;
const STREAM_IMPORT: u64 = 1 << 34;

fn mk(key: &str) -> String {
    let line = MK.lines().find(|l| l.starts_with(key)).unwrap_or_else(|| panic!("{key}"));
    line.split(":=").nth(1).unwrap().trim().to_string()
}

fn hex(key: &str) -> u64 {
    u64::from_str_radix(mk(key).trim_start_matches("0x"), 16).unwrap()
}

fn flat(s: &str) -> String {
    s.split_whitespace().collect()
}

#[test]
fn the_box_holds_the_rights_a_boxed_run_needs_and_no_more() {
    let need = CORE_EXEC | IPC | MEMORY | CRYPTO | FILE_SYSTEM | FOREIGN_EXEC;
    assert_eq!(hex("CAPSULE_REQUIRED_CAPS"), need);
    assert_eq!(hex("CAPSULE_OPTIONAL_CAPS"), DEBUG, "the guest console, development only");
    assert_eq!(hex("CAPSULE_CAPS_CEILING"), need | DEBUG);
    assert_eq!(mk("CAPSULE_DEV_ONLY"), "1");
}

#[test]
fn a_refused_right_stays_refused() {
    let most = hex("CAPSULE_CAPS_CEILING");
    for (name, bit) in [
        ("Network", NETWORK),
        ("StoreWrite", STORE_WRITE),
        ("LocalSign", LOCAL_SIGN),
        ("StreamImport", STREAM_IMPORT),
        ("GfxQuery", GFX_QUERY),
        ("GfxCreate", GFX_CREATE),
    ] {
        assert_eq!(most & bit, 0, "{name} is past the box's ceiling");
    }
    // The spawn asks the manifest's rights alone, so no grant widens them.
    let spawn = flat(SPAWN);
    assert!(spawn.contains(
        "pubconstBOX_CAPS:u64=Capability::CoreExec.bit()|Capability::IPC.bit()|Capability::Memory.bit()|Capability::Crypto.bit()|Capability::FileSystem.bit()|Capability::ForeignExec.bit();"
    ));
    assert!(spawn.contains("requested_caps:BOX_CAPS|crate::capabilities::serial_debug_cap(),"));
}

#[test]
fn nothing_off_the_machine_and_no_person_s_files_are_reachable() {
    assert_eq!(mk("CAPSULE_IPC_PEERS"), "vfs_pool", "the store, and no network service");
    assert!(!MK.lines().any(|l| l.starts_with("CAPSULE_DEV_CARGO_FEATURES")), "no dev route");
}

#[test]
fn only_a_process_spawn_holder_starts_the_box() {
    let tool = flat(TOOL);
    let held = tool.find("ifheld&caller_needs()!=caller_needs(){").expect("the admission");
    let after = &tool[held..];
    assert!(after.starts_with("ifheld&caller_needs()!=caller_needs(){letline=alloc::format!("));
    assert!(tool.contains(
        "#[cfg(feature=\"nonos-dev-attest\")]constfncaller_needs()->u64{crate::capabilities::Capability::ProcessSpawn.bit()}"
    ));
    // Any other build asks for every right, so no caller passes.
    assert!(tool
        .contains("#[cfg(not(feature=\"nonos-dev-attest\"))]constfncaller_needs()->u64{u64::MAX}"));
    assert!(after.find("returnErr(ERRNO_PERM);").unwrap() < after.find("box_words(&raw)").unwrap());
    assert!(tool.contains("letwords=super::box_words::box_words(&raw).ok_or(ERRNO_INVAL)?;"));
    // Unknown to a build without the box, and to any that is no development build.
    assert!(tool.contains(
        "if!cfg!(all(feature=\"nonos-dev-attest\",feature=\"nonos-capsule-linux-box\")){returnErr("
    ));
}

#[test]
fn the_box_is_the_one_tool_routed_before_the_subset_bound() {
    let run = flat(RUN);
    let routed =
        run.find("ifname==super::linux_box::TOOL{returnsuper::linux_box::run(argv);}").unwrap();
    assert!(routed < run.find("lettool=embedded(name)?;").unwrap());
    assert!(
        flat(BOUND).contains("pub(super)constEXEMPT:[&[u8];0]=[];"),
        "no tool is exempt by name"
    );
}
