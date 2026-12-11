// NONOS Operating System (AGPL-3.0-or-later)
//! The recoveryOS script names the volumes of NONOS by UUID only, holds each to
//! NONOS group and its name before it unlocks, mounts or registers
//! anything, checks for a paired 1TR first, and runs exactly bputil -nc -v
//! and kmutil configure-boot --raw at 0x800 from 0. Run here against stand-in
//! diskutil, bputil, shasum and kmutil: a volume of another group stops it
//! before either command. A field that is not a plain word is refused.

use super::fixture::{uuid_of, DEFAULT_GROUP, NONOS_GROUP};
use crate::recovery::{script, Target};
use std::path::{Path, PathBuf};

const SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn target<'a>(group: &'a str, system: &'a str, data: &'a str) -> Target<'a> {
    Target { group, system, data, sha256: SHA, dir: "nonos-install" }
}

#[test]
fn the_script_checks_the_volumes_and_1tr_then_runs_the_two_commands() {
    let (sys, data) = (uuid_of("disk3s8"), uuid_of("disk3s7"));
    let s = script(&target(NONOS_GROUP, &sys, &data), "nonos-install-mac 0.1.0").unwrap();
    let at = |needle: &str| s.find(needle).unwrap_or_else(|| panic!("missing {needle}"));
    let nc = at("bputil -nc -v \"$VGID\"");
    assert!(
        at("bputil -d -v") < nc && at("one true recoveryOS") < nc && at("grep -q ': Paired'") < nc
    );
    assert!(at("ours \"$DATA_UUID\"") < at("diskutil apfs unlockVolume"));
    assert!(at("ours \"$SYSTEM_UUID\"") < at("diskutil mount"));
    assert!(at("shasum -a 256") < nc, "the object is checked first");
    assert!(nc < at("kmutil configure-boot"));
    assert!(s.contains("--raw --entry-point 2048 --lowest-virtual-address 0 -v \"$SYSTEM\""));
    assert!(
        s.contains(&format!("VGID=\"{NONOS_GROUP}\"")) && s.contains(&sys) && s.contains(&data)
    );
    assert!(!s.contains("disk3"), "no device name reaches the script");
}

#[test]
fn a_field_that_is_not_a_uuid_or_a_plain_word_is_refused() {
    let (sys, data) = (uuid_of("disk3s8"), uuid_of("disk3s7"));
    assert!(script(&target(NONOS_GROUP, "disk3s8", &data), "x").is_none(), "a device name");
    assert!(script(&target(NONOS_GROUP, &sys, &sys), "x").is_none(), "one volume twice");
    assert!(script(&target("short", &sys, &data), "x").is_none());
    assert!(script(&target(&format!("{}\"", &NONOS_GROUP[..35]), &sys, &data), "x").is_none());
    assert!(script(&target(NONOS_GROUP, &sys, &data), "x\nrm -rf /").is_none());
    let mut t = target(NONOS_GROUP, &sys, &data);
    t.sha256 = "$(reboot)";
    assert!(script(&t, "x").is_none());
}

/// A recoveryOS of stand-ins in `dir`: diskutil answers `info` for the two
/// UUIDs with the given groups and names, mounted under `dir`; every
/// bputil -nc and kmutil call is written to `dir/calls`.
fn stand_ins(dir: &Path, sys: (&str, &str, &str), data: (&str, &str, &str)) {
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(dir.join("data/nonos-install")).unwrap();
    std::fs::write(dir.join("data/nonos-install/boot.bin"), b"stage").unwrap();
    let d = dir.display();
    let info = |(u, g, n): (&str, &str, &str), m: &str| {
        format!("  {u}) printf '   Volume Name:   {n}\\n   APFS Volume Group:   {g}\\n   Mount Point:   {d}/{m}\\n   Locked:   No\\n' ;;\n")
    };
    let tools = [
        ("diskutil", format!("case \"$1\" in info) case \"$2\" in\n{}{}  *) exit 1 ;; esac ;; *) exit 0 ;; esac\n", info(sys, "sys"), info(data, "data"))),
        ("bputil", format!("case \"$1\" in -d) printf 'Paired: Paired\\nOS environment: one true recoveryOS\\n' ;; *) echo \"bputil $*\" >>{d}/calls ;; esac\n")),
        ("shasum", format!("echo \"{SHA}  $3\"\n")),
        ("kmutil", format!("echo \"kmutil $*\" >>{d}/calls\n")),
    ];
    for (name, body) in tools {
        let p = bin.join(name);
        std::fs::write(&p, format!("#!/bin/sh\n{body}")).unwrap();
        std::process::Command::new("chmod").arg("+x").arg(&p).status().unwrap();
    }
}

fn run(sys: (&str, &str, &str), data: (&str, &str, &str), tag: &str) -> (bool, String) {
    let dir: PathBuf = std::env::temp_dir().join(format!("nonos-rec-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    stand_ins(&dir, sys, data);
    let s = script(&target(NONOS_GROUP, sys.0, data.0), "test").unwrap();
    let path = std::env::var("PATH").unwrap_or_default();
    let ok = std::process::Command::new("sh")
        .arg("-c")
        .arg(s)
        .env("PATH", format!("{}:{path}", dir.join("bin").display()))
        .output()
        .unwrap()
        .status
        .success();
    let calls = std::fs::read_to_string(dir.join("calls")).unwrap_or_default();
    std::fs::remove_dir_all(&dir).unwrap();
    (ok, calls)
}

#[test]
fn the_script_registers_the_stage_on_nonos_system_volume() {
    let (sys, data) = (uuid_of("disk3s8"), uuid_of("disk3s7"));
    let (ok, calls) = run((&sys, NONOS_GROUP, "NONOS"), (&data, NONOS_GROUP, "NONOS - Data"), "ok");
    assert!(ok, "{calls}");
    let lines: Vec<&str> = calls.lines().collect();
    assert_eq!(lines[0], format!("bputil -nc -v {NONOS_GROUP}"));
    assert!(
        lines[1].starts_with("kmutil configure-boot -c ") && lines[1].ends_with("/sys"),
        "{}",
        lines[1]
    );
}

#[test]
fn a_volume_of_another_group_or_name_stops_the_script_before_either_command() {
    let (sys, data) = (uuid_of("disk3s8"), uuid_of("disk3s7"));
    let cases = [
        ((&sys, DEFAULT_GROUP, "Macintosh HD"), (&data, NONOS_GROUP, "NONOS - Data")),
        ((&sys, DEFAULT_GROUP, "NONOS"), (&data, NONOS_GROUP, "NONOS - Data")),
        ((&sys, NONOS_GROUP, "NONOS"), (&data, DEFAULT_GROUP, "NONOS - Data")),
        ((&sys, NONOS_GROUP, "NONOS"), (&data, NONOS_GROUP, "Macintosh HD - Data")),
    ];
    for (i, (s, d)) in cases.into_iter().enumerate() {
        let (ok, calls) = run((s.0, s.1, s.2), (d.0, d.1, d.2), &format!("bad{i}"));
        assert!(!ok && calls.is_empty(), "case {i}: {calls}");
    }
}

#[test]
fn the_script_is_valid_sh() {
    let (sys, data) = (uuid_of("disk3s8"), uuid_of("disk3s7"));
    let s = script(&target(NONOS_GROUP, &sys, &data), "nonos-install-mac 0.1.0").unwrap();
    let ok =
        std::process::Command::new("sh").arg("-n").arg("-c").arg(s).status().unwrap().success();
    assert!(ok, "sh -n refused the script");
}
