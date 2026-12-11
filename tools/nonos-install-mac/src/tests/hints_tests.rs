// NONOS Operating System (AGPL-3.0-or-later)
//! Every command a stop tells the owner to run is given as they must type
//! it on the Mac: with sudo, since the installer and the changes of diskutil run
//! as root.

use super::fixture::*;
use super::flow_tests::REC;
use crate::flow_prepare::prepare;
use crate::guard::MIN_FREE;

/// The commands in `logged` given without sudo: in backquotes, or as a
/// step on a line of its own.
fn bare(logged: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for line in logged {
        for cmd in ["nonos-install-mac ", "diskutil "] {
            let quoted = line.match_indices(&format!("`{cmd}")).count();
            let stepped = line.trim_start().starts_with(cmd);
            if quoted > 0 || stepped {
                out.push(line.clone());
            }
        }
    }
    out
}

#[test]
fn a_volume_added_but_unrecorded_names_its_removal_with_sudo() {
    let mut mac = Recorded::new(&MACOS, MIN_FREE, true);
    mac.add_fails = Some(true);
    assert!(prepare(&mut mac, false, REC).is_err());
    assert!(mac.logged.iter().any(|l| l.contains("`sudo ")), "{:?}", mac.logged);
    assert_eq!(bare(&mac.logged), Vec::<String>::new());
}

#[cfg(feature = "partition")]
#[test]
fn every_partition_stop_names_its_commands_with_sudo() {
    use crate::flow_partition::partition;
    const NOW: u64 = 1_796_472_000;
    let mut logs = Vec::new();
    for knob in 0..4 {
        let mut mac = Recorded::m5();
        match knob {
            0 => mac.part_fails = true,
            1 => mac.writes_ok = Some(2),
            2 => mac.resize_fails = true,
            _ => mac.list_fails_after_add = true,
        }
        assert!(partition(&mut mac, 0, REC, NOW).is_err());
        // A second run, refused on the record the first left.
        let _ = partition(&mut mac, 0, REC, NOW);
        logs.extend(mac.logged);
    }
    assert!(logs.iter().any(|l| l.contains("sudo diskutil")), "{logs:?}");
    assert_eq!(bare(&logs), Vec::<String>::new());
}
