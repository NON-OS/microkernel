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
use std::process::Command;

const SHA: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn target<'a>(group: &'a str, system: &'a str, data: &'a str) -> Target<'a> {
    Target { group, system, data, sha256: SHA, dir: "nonos-install", macho: false }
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
/// How the stand-in diskutil shows the system volume.
#[derive(Clone, Copy)]
enum Show {
    Mounted,
    Unmounted,
    /// Mounted, but at a path that is not a directory: a snapshot mount
    /// recoveryOS left elsewhere.
    Elsewhere,
    /// Its Volume Name line twice.
    DoubledLabel,
    /// Mounted, then elsewhere once bputil -nc has run.
    Moves,
}

/// The SHA-256 tool the stand-in recoveryOS has.
#[derive(Clone, Copy, PartialEq)]
enum Digest {
    Shasum,
    Openssl,
    Sha256sum,
    Neither,
}

fn stand_ins(
    dir: &Path,
    sys: (&str, &str, &str),
    data: (&str, &str, &str),
    show: Show,
    digest: Digest,
) {
    let bin = dir.join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::create_dir_all(dir.join("data/nonos-install")).unwrap();
    std::fs::create_dir_all(dir.join("sys")).unwrap();
    std::fs::create_dir_all(dir.join("moved")).unwrap();
    std::fs::write(dir.join("data/nonos-install/boot.bin"), b"stage").unwrap();
    let d = dir.display();
    let info = |(u, g, n): (&str, &str, &str), m: &str, show: Show| {
        let (mounted, point, extra) = match show {
            Show::Mounted => ("Yes", format!("{d}/{m}"), String::new()),
            Show::Unmounted => ("No", String::new(), String::new()),
            Show::Elsewhere => ("Yes", format!("{d}/snapshot-mount"), String::new()),
            Show::DoubledLabel => ("Yes", format!("{d}/{m}"), format!("   Volume Name:   {n}\\n")),
            Show::Moves => (
                "Yes",
                format!("$([ -f {d}/calls ] && echo {d}/moved || echo {d}/{m})"),
                String::new(),
            ),
        };
        format!("  {u}) printf '   Volume Name:   {n}\\n{extra}   APFS Volume Group:   {g}\\n   Mounted:   {mounted}\\n   Mount Point:   %s\\n   Locked:   No\\n' \"{point}\" ;;\n")
    };
    let tools = [
        ("diskutil", format!("case \"$1\" in info) case \"$2\" in\n{}{}  *) exit 1 ;; esac ;; *) exit 0 ;; esac\n", info(sys, "sys", show), info(data, "data", Show::Mounted))),
        ("bputil", format!("case \"$1\" in -d) printf 'Paired: Paired\\nOS environment: one true recoveryOS\\n' ;; *) echo \"bputil $*\" >>{d}/calls ;; esac\n")),
        ("shasum", format!("echo \"{SHA}  $3\"\n")),
        ("openssl", format!("echo \"SHA2-256($3)= {SHA}\"\n")),
        ("sha256sum", format!("echo \"{SHA}  $1\"\n")),
        ("kmutil", format!("echo \"kmutil $*\" >>{d}/calls\n")),
    ];
    let keep = match digest {
        Digest::Shasum => "shasum",
        Digest::Openssl => "openssl",
        Digest::Sha256sum => "sha256sum",
        Digest::Neither => "",
    };
    let digests = ["shasum", "openssl", "sha256sum"];
    for (name, body) in tools.into_iter().filter(|t| t.0 == keep || !digests.contains(&t.0)) {
        let p = bin.join(name);
        std::fs::write(&p, format!("#!/bin/sh\n{body}")).unwrap();
        Command::new("chmod").arg("+x").arg(&p).status().unwrap();
    }
    // The script ordinary tools, and nothing else from this host.
    for tool in ["sed", "grep", "cut", "date", "cp", "cat", "tee"] {
        let found =
            Command::new("sh").arg("-c").arg(format!("command -v {tool}")).output().unwrap();
        let at = String::from_utf8(found.stdout).unwrap();
        std::os::unix::fs::symlink(at.trim(), bin.join(tool)).unwrap();
    }
}

static RUNS: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn run(sys: (&str, &str, &str), data: (&str, &str, &str), tag: &str) -> (bool, String) {
    run_shown(sys, data, tag, Show::Mounted)
}

fn run_shown(
    sys: (&str, &str, &str),
    data: (&str, &str, &str),
    tag: &str,
    show: Show,
) -> (bool, String) {
    run_with(sys, data, tag, show, Digest::Shasum)
}

fn run_with(
    sys: (&str, &str, &str),
    data: (&str, &str, &str),
    tag: &str,
    show: Show,
    digest: Digest,
) -> (bool, String) {
    let r = run_full(sys, data, tag, show, digest);
    (r.ok, r.calls)
}

/// One run: its exit, the commands it ran, what it printed, and whether
/// its log reached the data volume.
struct Run {
    ok: bool,
    calls: String,
    out: String,
    log_kept: bool,
}

fn run_full(
    sys: (&str, &str, &str),
    data: (&str, &str, &str),
    tag: &str,
    show: Show,
    digest: Digest,
) -> Run {
    // One at a time: a stand-in written while another test forks can be
    // held open by that child, and exec then fails with ETXTBSY.
    let _one = RUNS.lock().unwrap_or_else(|e| e.into_inner());
    let dir: PathBuf = std::env::temp_dir().join(format!("nonos-rec-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    stand_ins(&dir, sys, data, show, digest);
    let s = script(&target(NONOS_GROUP, sys.0, data.0), "test").unwrap();
    let ran =
        Command::new("/bin/sh").arg("-c").arg(s).env("PATH", dir.join("bin")).output().unwrap();
    let calls = std::fs::read_to_string(dir.join("calls")).unwrap_or_default();
    let log_kept = dir.join("data/nonos-install/recovery.log").exists();
    std::fs::remove_dir_all(&dir).unwrap();
    let out = String::from_utf8_lossy(&ran.stdout).into_owned();
    Run { ok: ran.status.success(), calls, out, log_kept }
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
fn the_script_keeps_no_file_but_its_log_in_tmp() {
    // Under a fixed name there, a second run empties what the first reads.
    let (sys, data) = (uuid_of("disk3s8"), uuid_of("disk3s7"));
    let s = script(&target(NONOS_GROUP, &sys, &data), "nonos-install-mac 0.1.0").unwrap();
    let kept: Vec<&str> = s.lines().filter(|l| l.contains("/tmp")).collect();
    assert_eq!(kept, ["LOG=/tmp/nonos-recovery.log"]);
}

#[test]
fn the_script_is_valid_sh() {
    let (sys, data) = (uuid_of("disk3s8"), uuid_of("disk3s7"));
    let s = script(&target(NONOS_GROUP, &sys, &data), "nonos-install-mac 0.1.0").unwrap();
    let ok = Command::new("sh").arg("-n").arg("-c").arg(s).status().unwrap().success();
    assert!(ok, "sh -n refused the script");
}

#[test]
fn an_unmounted_misplaced_or_doubly_labelled_system_volume_stops_before_either_command() {
    let (sys, data) = (uuid_of("disk3s8"), uuid_of("disk3s7"));
    let nonos = (sys.as_str(), NONOS_GROUP, "NONOS");
    let nonos_data = (data.as_str(), NONOS_GROUP, "NONOS - Data");
    for (i, show) in [Show::Unmounted, Show::Elsewhere, Show::DoubledLabel].into_iter().enumerate()
    {
        let (ok, calls) = run_shown(nonos, nonos_data, &format!("show{i}"), show);
        assert!(!ok && calls.is_empty(), "case {i}: {calls}");
    }
}

#[test]
fn a_system_volume_that_moves_after_bputil_is_never_given_to_kmutil() {
    let (sys, data) = (uuid_of("disk3s8"), uuid_of("disk3s7"));
    let nonos = (sys.as_str(), NONOS_GROUP, "NONOS");
    let nonos_data = (data.as_str(), NONOS_GROUP, "NONOS - Data");
    let (ok, calls) = run_shown(nonos, nonos_data, "moves", Show::Moves);
    assert!(!ok, "{calls}");
    assert_eq!(calls.lines().collect::<Vec<_>>(), [format!("bputil -nc -v {NONOS_GROUP}")]);
}

#[test]
fn openssl_or_sha256sum_stands_in_for_a_missing_shasum_and_none_stops_the_script() {
    let (sys, data) = (uuid_of("disk3s8"), uuid_of("disk3s7"));
    let nonos = (sys.as_str(), NONOS_GROUP, "NONOS");
    let nonos_data = (data.as_str(), NONOS_GROUP, "NONOS - Data");
    for (tag, d) in [("openssl", Digest::Openssl), ("sha256sum", Digest::Sha256sum)] {
        let (ok, calls) = run_with(nonos, nonos_data, tag, Show::Mounted, d);
        assert!(ok && calls.lines().count() == 2, "{tag}: {calls}");
    }
    let (ok, calls) = run_with(nonos, nonos_data, "neither", Show::Mounted, Digest::Neither);
    assert!(!ok && calls.is_empty(), "{calls}");
}

#[test]
fn a_stop_after_bputil_says_the_policy_is_lowered_and_how_to_finish_or_undo_it() {
    let (sys, data) = (uuid_of("disk3s8"), uuid_of("disk3s7"));
    let nonos = (sys.as_str(), NONOS_GROUP, "NONOS");
    let nonos_data = (data.as_str(), NONOS_GROUP, "NONOS - Data");
    let r = run_full(nonos, nonos_data, "lowered", Show::Moves, Digest::Shasum);
    assert!(!r.ok && r.log_kept, "{}", r.out);
    assert!(r.out.contains("NONOS's boot policy is lowered"), "{}", r.out);
    assert!(r.out.contains(&format!("bputil -f -v {NONOS_GROUP}")), "{}", r.out);
    // The policy as it stands, and the exact command that finishes the step.
    let state = r.out.split("Its policy now:").nth(1).unwrap_or_default();
    assert!(state.contains("OS environment: one true recoveryOS"), "{}", r.out);
    assert!(state.contains("/nonos-install/recovery.sh\""), "{}", r.out);
    assert!(state.contains("to finish, in this recoveryOS: sh \"/"), "{}", r.out);
    let early = run_full(nonos, nonos_data, "early", Show::Unmounted, Digest::Shasum);
    assert!(
        !early.ok && !early.out.contains("lowered"),
        "nothing lowered, nothing said: {}",
        early.out
    );
    let done = run_full(nonos, nonos_data, "done", Show::Mounted, Digest::Shasum);
    assert!(done.ok && done.log_kept && !done.out.contains("lowered"), "{}", done.out);
}
