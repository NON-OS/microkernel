// NONOS Operating System (AGPL-3.0-or-later)
//! The recoveryOS script over volumes that are locked, mounted already or not
//! mounted. The tools of recoveryOS are functions of the same shell, set
//! before the script, so each does what the case says and logs its call.

use super::fixture::{uuid_of, NONOS_GROUP};
use crate::recovery::{script, Target};
use std::process::Command;

/// Runs the script with `locked` and `mounted` as diskutil says them of the
/// data volume, where every `diskutil mount` fails and an unlock exits with
/// `unlock`. Its exit, and the calls that change something.
fn run(tag: &str, locked: &str, mounted: &str, unlock: u8) -> (bool, Vec<String>) {
    let (system, data) = (uuid_of("disk3s8"), uuid_of("disk3s7"));
    let sha256 = &"0123456789abcdef".repeat(4);
    let (group, dir) = (NONOS_GROUP, "nonos-install");
    let t = Target { group, system: &system, data: &data, sha256, dir, macho: false };
    let at = std::env::temp_dir().join(format!("nonos-mount-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(at.join(dir)).unwrap();
    let d = at.display();
    let tools = format!(
        r#"calls() {{ echo "$*" >>"{d}/calls"; }}
diskutil() {{
    case "$1" in
    info)
        name=NONOS; yes=Yes; lock=No
        [ "$2" = "{data}" ] && name="NONOS - Data" && yes={mounted} && lock={locked}
        printf '   Volume Name:   %s\n   APFS Volume Group:   {group}\n' "$name"
        printf '   Mounted:   %s\n   Mount Point:   {d}\n   Locked:   %s\n' "$yes" "$lock" ;;
    mount) return 1 ;;
    *) calls "$1 $2"; return {unlock} ;;
    esac
}}
bputil() {{ [ "$1" = -d ] && printf 'x: Paired\none true recoveryOS\n' || calls bputil; }}
shasum() {{ echo "{sha256}  $3"; }}
kmutil() {{ calls kmutil; }}
"#
    );
    let text = tools + &script(&t, "test").unwrap();
    let ran = Command::new("/bin/sh").arg("-c").arg(text).output().unwrap();
    let calls = std::fs::read_to_string(at.join("calls")).unwrap_or_default();
    std::fs::remove_dir_all(&at).unwrap();
    (ran.status.success(), calls.lines().map(str::to_owned).collect())
}

#[test]
fn volumes_mounted_already_need_no_mount_of_the_script() {
    assert_eq!(run("there", "No", "Yes", 0), (true, vec!["bputil".into(), "kmutil".into()]));
}

#[test]
fn a_locked_data_volume_is_unlocked_first_and_stops_the_script_if_it_is_not() {
    let unlock = "apfs unlockVolume".to_owned();
    let all = vec![unlock.clone(), "bputil".into(), "kmutil".into()];
    assert_eq!(run("locked", "Yes", "Yes", 0), (true, all));
    assert_eq!(run("shut", "Yes", "Yes", 1), (false, vec![unlock]));
}

#[test]
fn a_folder_that_is_there_is_not_a_volume_that_is_mounted() {
    assert_eq!(run("folder", "No", "No", 0), (false, vec![]));
}
