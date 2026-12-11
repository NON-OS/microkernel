// NONOS Operating System (AGPL-3.0-or-later)
//! The recoveryOS script names the NONOS group and volumes only, checks for
//! a paired 1TR first, and runs exactly bputil -nc -v and kmutil
//! configure-boot --raw at 0x800 from 0; a field that is not a plain word is
//! refused rather than written into a shell script.

use super::fixture::NONOS_GROUP;
use crate::recovery::{script, Target};

const SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn target<'a>(group: &'a str, data: &'a str) -> Target<'a> {
    Target { group, system: "disk3s8", data, sha256: SHA, dir: "nonos-install" }
}

#[test]
fn the_script_checks_1tr_then_runs_the_two_commands() {
    let s = script(&target(NONOS_GROUP, "disk3s7"), "nonos-install-mac 0.1.0").unwrap();
    let at = |needle: &str| s.find(needle).unwrap_or_else(|| panic!("missing {needle}"));
    assert!(at("bputil -d -v") < at("bputil -nc -v \"$VGID\""));
    assert!(at("grep -q ': Paired'") < at("bputil -nc -v \"$VGID\""));
    assert!(at("one true recoveryOS") < at("bputil -nc -v \"$VGID\""));
    assert!(at("shasum -a 256") < at("bputil -nc -v \"$VGID\""), "the object is checked first");
    assert!(at("bputil -nc -v \"$VGID\"") < at("kmutil configure-boot"));
    assert!(s.contains("kmutil configure-boot -c \"$OBJECT\" --raw --entry-point 2048 --lowest-virtual-address 0 -v \"$SYSTEM\""));
    assert!(s.contains(&format!("VGID=\"{NONOS_GROUP}\"")));
    assert!(s.contains("diskutil apfs unlockVolume \"$DATA_DEV\""));
    assert!(s.starts_with("#!/bin/sh\n"));
}

#[test]
fn a_field_that_is_not_a_plain_word_is_refused() {
    let quote = "9E8D7C6B-5A49-4837-8261-504F3E2D1C0\"";
    assert!(script(&target(quote, "disk3s7"), "x").is_none());
    assert!(script(&target("short", "disk3s7"), "x").is_none());
    assert!(script(&target(NONOS_GROUP, "disk3s7; rm -rf /"), "x").is_none());
    assert!(script(&target(NONOS_GROUP, "disk3s7"), "x\nrm -rf /").is_none());
    let mut t = target(NONOS_GROUP, "disk3s7");
    t.sha256 = "$(reboot)";
    assert!(script(&t, "x").is_none());
}

#[test]
fn the_script_is_valid_sh() {
    let s = script(&target(NONOS_GROUP, "disk3s7"), "nonos-install-mac 0.1.0").unwrap();
    let path = std::env::temp_dir().join(format!("nonos-recovery-{}.sh", std::process::id()));
    std::fs::write(&path, s).unwrap();
    let ok = std::process::Command::new("sh").arg("-n").arg(&path).status().unwrap().success();
    std::fs::remove_file(&path).unwrap();
    assert!(ok, "sh -n refused the script");
}
