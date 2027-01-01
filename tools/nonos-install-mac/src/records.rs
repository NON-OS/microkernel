// NONOS Operating System (AGPL-3.0-or-later)
//! The install record in two places: the copy in the invoking person
//! Library, which they (and any program running as them) can write, and a
//! copy only root can, ROOT_RECORD, mode 0600 in a folder of mode 0700.
//! Uninstall drives the diskutil of the root from the record, so a record the
//! the account of person could have rewritten is never enough on its own: both
//! are read, and anything but two identical copies (or neither) stops the
//! installer before it acts. Every update writes the copy of the root first,
//! so a run killed between the two leaves that copy ahead: where it holds
//! every line of the other and more, it is the record.

use crate::flow::Stop;
use crate::guard::Refusal;
use crate::mac::Mac;
use crate::record::{parse, render, Record};

/// root copy of the install record. On macOS /var is a symbolic link to
/// private/var, and files.rs never follows a link, so the path is the real
/// one.
pub const ROOT_RECORD: &str = "/private/var/db/nonos-install/install-record.txt";

/// The record, if there is one: None when neither copy exists; refused
/// when only one does, they differ (but for `ahead`), or they are not a
/// record this program writes.
pub fn load<M: Mac>(mac: &mut M, at: &str) -> Result<Option<Record>, Stop> {
    let (user, root) = (mac.read(at), mac.read(ROOT_RECORD));
    let same = match (&user, &root) {
        (None, None) => return Ok(None),
        // What `save` leaves of a first record it could not write twice.
        (None, Some(r)) if r.is_empty() => return Ok(None),
        (Some(u), Some(r)) => u == r,
        _ => false,
    };
    if let Some(record) = user.as_deref().filter(|_| same).and_then(parse) {
        return Ok(Some(record));
    }
    if let Some(record) = user.as_deref().zip(root.as_deref()).and_then(|(u, r)| ahead(u, r)) {
        mac.log(&format!(
            "a run stopped before it wrote {at}: going on by {ROOT_RECORD}, which has all its lines"
        ));
        return Ok(Some(record));
    }
    mac.log(&format!(
        "the install record {at} and root's copy {ROOT_RECORD} are not the same record: stopping"
    ));
    if user.is_none_or(|u| u.is_empty()) {
        mac.log(
            "there is no copy of yours: `sudo nonos-install-mac uninstall --adopt-user-record` \
             checks root's against the disk, keeps it as yours too, and uninstalls",
        );
        return Err(Stop::Refused(Refusal::RecordsDiffer));
    }
    mac.log(
        "if your copy is right, `sudo nonos-install-mac uninstall --adopt-user-record` \
         checks it against the disk, keeps it as root's copy too, and uninstalls",
    );
    Err(Stop::Refused(Refusal::RecordsDiffer))
}

/// The record in the copy of the root, when it has every line of the copy of
/// the person, which names something, and more.
fn ahead(user: &[u8], root: &[u8]) -> Option<Record> {
    let (mine, record) = (render(&parse(user)?), parse(root)?);
    let theirs = render(&record);
    let held = mine.lines().all(|l| theirs.lines().any(|t| t == l));
    (!mine.is_empty() && held).then_some(record)
}

/// Write `record` to both copies, root first; false if either fails. Where
/// the second does, the first is put back as it was, or left empty where
/// there was none, so the two still agree on what was there before.
pub fn save<M: Mac>(mac: &mut M, at: &str, record: &Record) -> bool {
    let (was, text) = (mac.read(ROOT_RECORD), render(record));
    if !mac.write_private(ROOT_RECORD, text.as_bytes()) {
        return false;
    }
    let both = mac.write(at, text.as_bytes(), false);
    if !both {
        mac.write_private(ROOT_RECORD, &was.unwrap_or_default());
    }
    both
}
