// NONOS Operating System (AGPL-3.0-or-later)
//! `prepare` where the Mac answers at the edge: a backup named by nothing but
//! a line end, another volume made at the same time, and a volume of macOS
//! that is not the first renamed under it.

use super::fixture::*;
use super::flow_tests::REC;
use super::hooked::Hooked;
use crate::flow::Stop;
use crate::flow_prepare::prepare;
use crate::guard::{Refusal, MIN_FREE};
use crate::mac::Ran;
use crate::record::parse;

const WAIVED: &str = "going on without a backup, as the person said";

#[test]
fn a_backup_with_no_name_is_none() {
    let mut mac = Recorded::new(&MACOS, MIN_FREE, true);
    let at = |_: &mut Recorded, c: &str| {
        c.starts_with("tmutil").then(|| Ran { ok: true, out: b" \n".to_vec() })
    };
    let r = prepare(&mut Hooked { mac: &mut mac, at }, false, REC);
    assert_eq!(r, Err(Stop::Refused(Refusal::NoBackup)));
    assert!(!mac.ran.iter().any(|c| c.contains("addVolume")));
}

#[test]
fn only_a_backup_that_was_waived_is_said_to_be() {
    for (backup, waived) in [(true, true), (true, false), (false, true)] {
        let mut mac = Recorded::new(&MACOS, MIN_FREE, backup);
        assert_eq!(prepare(&mut mac, waived, REC), Ok(()));
        let said = mac.logged.iter().any(|l| l == WAIVED);
        assert_eq!(said, !backup, "backup {backup}, waived {waived}");
    }
}

#[test]
fn a_volume_another_program_made_meanwhile_is_not_recorded() {
    let mut mac = Recorded::new(&MACOS, MIN_FREE, true);
    let at = |m: &mut Recorded, c: &str| {
        if c.contains("addVolume") {
            m.vols.insert(0, ("disk3s20", "Projects", &[], None, None));
        }
        None
    };
    assert_eq!(prepare(&mut Hooked { mac: &mut mac, at }, false, REC), Ok(()));
    let nonos = mac.vols.iter().find(|v| v.1 == "NONOS").unwrap().0;
    assert_eq!(parse(&mac.files[REC]).unwrap().volume, Some(uuid_of(nonos)));
}

#[test]
fn any_volume_of_macos_that_reads_differently_stops_prepare() {
    for changed in [0, 4] {
        assert_eq!(MACOS[changed].3, Some(DEFAULT_GROUP));
        let mut mac = Recorded::new(&MACOS, MIN_FREE, true);
        let at = match changed {
            0 => |m: &mut Recorded, c: &str| rename(m, c, 0),
            _ => |m: &mut Recorded, c: &str| rename(m, c, 4),
        };
        let r = prepare(&mut Hooked { mac: &mut mac, at }, false, REC);
        assert_eq!(r, Err(Stop::Refused(Refusal::DefaultChanged)), "volume {changed}");
    }
}

fn rename(m: &mut Recorded, c: &str, volume: usize) -> Option<Ran> {
    if c.contains("addVolume") {
        m.vols[volume].1 = "Another name";
    }
    None
}
