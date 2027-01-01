// NONOS Operating System (AGPL-3.0-or-later)
//! Each command failing once, or cut off once, at every step it takes in
//! turn, and what is left behind: macOS as it was, and a NONOS volume or
//! area only where the record, or the words of the stop, lead to its removal.

use super::fixture::*;
use super::flow_tests::{record, NONOS, REC};
use super::verify_tests::{object, test_keys};
use crate::flow::{Stop, DIR};
use crate::flow_prepare::prepare;
use crate::flow_stage::stage;
use crate::flow_uninstall::uninstall;
use crate::guard::MIN_FREE;
use crate::verify::sha256_hex;
use std::panic::{catch_unwind, AssertUnwindSafe};

pub type Flow = fn(&mut Recorded) -> Result<(), Stop>;

/// `flow` on a Mac `ready` makes, for each of its steps in turn: failing
/// there, or killed there when `kill`. A failed step is the last that could
/// change a disk, and the flow says it stopped; `then` is given the Mac left behind.
/// The number of steps the whole flow takes.
pub fn each_step(
    ready: fn() -> Recorded,
    flow: Flow,
    kill: bool,
    then: fn(Recorded, usize),
) -> usize {
    for step in 0.. {
        let mut mac = ready();
        mac.steps = 0;
        *(if kill { &mut mac.dies_at } else { &mut mac.fails_at }) = Some(step);
        let ran = catch_unwind(AssertUnwindSafe(|| flow(&mut mac)));
        match ran {
            Ok(end) if mac.steps == step => {
                assert_eq!(end, Ok(()), "a run with no step stopped");
                return step;
            }
            _ => {}
        }
        assert!(!matches!(ran, Ok(Ok(()))), "step {step} failed and nothing said so");
        let after = mac.ran.iter().skip_while(|c| *c != FAILED);
        let changes = ["Volume disk", "erase", "resize", "addPartition", "delete"];
        let more: Vec<_> = after.filter(|c| changes.iter().any(|w| c.contains(w))).collect();
        assert!(more.is_empty(), "step {step} failed and the run went on to {more:?}");
        (mac.fails_at, mac.dies_at) = (None, None);
        then(mac, step);
    }
    unreachable!()
}

#[test]
fn prepare_failing_at_any_step_leaves_no_volume_it_does_not_lead_to() {
    let run: Flow = |m| prepare(m, false, REC);
    let steps = each_step(Recorded::m5, run, false, |mut mac, step| {
        let macos = Recorded::m5().vols;
        assert_eq!(mac.vols[..macos.len()], macos[..], "step {step}");
        if mac.vols.len() > macos.len() && uninstall(&mut mac, REC).is_err() {
            let by_hand = "run `sudo diskutil apfs deleteVolume <its APFS Volume UUID>`";
            assert!(mac.logged.iter().any(|l| l.contains(by_hand)), "step {step}");
            mac.vols.pop();
        }
        assert_eq!(mac.vols, macos, "step {step}");
        assert_eq!(prepare(&mut mac, false, REC), Ok(()), "step {step}: and it can run again");
    });
    assert!(steps > 10, "{steps}");
}

/// A file refused on the NONOS data volume ends the stage there: none after
/// it is written, no hash of a script is given to write down, and the next
/// run writes them all.
#[test]
fn a_file_stage_cannot_write_ends_it_and_the_next_run_writes_all() {
    let files = ["boot.bin", "recovery.sh", "install-record.txt"];
    let at = |f: &str| format!("/Volumes/NONOS - Data/{DIR}/{f}");
    let (k, o) = (test_keys(40), object());
    let staged = |mac: &mut Recorded| {
        stage(mac, &o, &sha256_hex(&o), &k.sign(&o), &k.keys(), "test", REC).map(|_| ())
    };
    for (i, file) in files.iter().enumerate() {
        let mut mac = Recorded::new(&[MACOS.as_slice(), &NONOS].concat(), MIN_FREE, true);
        record(&mut mac, Some("disk3s7"), None);
        mac.refuses = Some(Box::leak(at(file).into_boxed_str()));
        let r = staged(&mut mac);
        assert_eq!(r, Err(Stop::Command("writing to the NONOS data volume")), "{file}");
        for (j, f) in files.iter().enumerate() {
            assert_eq!(mac.files.contains_key(&at(f)), j < i, "{f} with {file} refused");
        }
        assert!(!mac.logged.iter().any(|l| l.contains("write it down")), "{file}");
        mac.refuses = None;
        assert_eq!(staged(&mut mac), Ok(()), "{file}");
        assert!(files.iter().all(|f| mac.files.contains_key(&at(f))), "{file}");
    }
}
