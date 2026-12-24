// NONOS Operating System (AGPL-3.0-or-later)

//! One vfs ask for the stage the restore stands at, its answer applied.

use alloc::vec::Vec;

use nonos_app_skeleton::clients::vfs;
use nonos_policy_proto::kept_values::VALUES_ASK;
use nonos_policy_proto::settings_record::VALUES_PATH;
use nonos_policy_proto::setup_record::{check_record, is_done, ANSWERS_LEN, ANSWERS_PATH};
use nonos_policy_proto::setup_record::{DONE, DONE_PATH};

use super::super::stage::{got_of, Failed, Got, Stage};
use super::super::{apply, values};
use crate::progress::VFS_DEADLINE_MS;

/* One byte past each record, so a longer file fails is_done or check_record
 * rather than being cut to a marker or a record that passes. */
pub(super) fn ask(stage: Stage, pid: u32) -> Got {
    match (stage, stage_read(stage, pid)) {
        // Refused is asked again on a later pass, as a late answer is:
        // taken for absent it would finish the restore with defaults, and
        // every kept setting, network and privacy among them, would fall
        // back unsaid.
        (_, Some(Err(Failed::Refused))) => {
            super::shown::refused(stage);
            got_of(Failed::Refused)
        }
        (_, Some(Err(Failed::Late))) => got_of(Failed::Late),
        (Stage::Marker, Some(Ok(raw))) if is_done(&raw) => Got::Yes,
        (Stage::Answers, Some(Ok(raw))) => match check_record(&raw) {
            Ok(record) => {
                apply::apply(record);
                Got::Yes
            }
            Err(why) => {
                apply::refused(why.name());
                Got::No
            }
        },
        (Stage::Answers, _) => {
            apply::say(b"[POLICY] setup marker without answers: nothing restored\n");
            Got::No
        }
        (Stage::Values, Some(Ok(raw))) => {
            values::apply(&raw);
            Got::Yes
        }
        (Stage::Settle, None) => super::wait::settle(),
        (Stage::Finished, _) => Got::Yes,
        _ => Got::No,
    }
}

fn stage_read(stage: Stage, pid: u32) -> Option<Result<Vec<u8>, Failed>> {
    let (path, max) = match stage {
        Stage::Marker => (DONE_PATH, DONE.len() + 1),
        Stage::Answers => (ANSWERS_PATH, ANSWERS_LEN + 1),
        Stage::Values => (VALUES_PATH, VALUES_ASK),
        Stage::Settle | Stage::Finished => return None,
    };
    Some(vfs::read_file_why(pid, path, max as u32, VFS_DEADLINE_MS).map_err(|why| match why {
        vfs::ReadFailed::Late => Failed::Late,
        vfs::ReadFailed::Absent | vfs::ReadFailed::Invalid => Failed::Absent,
        vfs::ReadFailed::Refused(_) | vfs::ReadFailed::Unread(_) => Failed::Refused,
    }))
}
