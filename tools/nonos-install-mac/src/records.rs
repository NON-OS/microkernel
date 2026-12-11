// NONOS Operating System (AGPL-3.0-or-later)
//! The install record in two places: the copy in the invoking person
//! Library, which they (and any program running as them) can write, and a
//! copy only root can, ROOT_RECORD, mode 0600 in a folder of mode 0700.
//! Uninstall drives the diskutil of the root from the record, so a record the
//! the account of person could have rewritten is never enough on its own: both
//! are read, and anything but two identical copies (or neither) stops the
//! installer before it acts. Every update writes the copy of the root first.

use crate::flow::Stop;
use crate::guard::Refusal;
use crate::mac::Mac;
use crate::record::{parse, render, Record};

/// root copy of the install record. On macOS /var is a symbolic link to
/// private/var, and files.rs never follows a link, so the path is the real
/// one.
pub const ROOT_RECORD: &str = "/private/var/db/nonos-install/install-record.txt";

/// The record, if there is one: None when neither copy exists; refused
/// when only one does, they differ, or they are not a record this program
/// writes.
pub fn load<M: Mac>(mac: &mut M, at: &str) -> Result<Option<Record>, Stop> {
    let (user, root) = (mac.read(at), mac.read(ROOT_RECORD));
    let same = match (&user, &root) {
        (None, None) => return Ok(None),
        (Some(u), Some(r)) => u == r,
        _ => false,
    };
    if let Some(record) = user.filter(|_| same).as_deref().and_then(parse) {
        return Ok(Some(record));
    }
    mac.log(&format!(
        "the install record {at} and root's copy {ROOT_RECORD} are not the same record: stopping"
    ));
    mac.log(
        "if your copy is right, `sudo nonos-install-mac uninstall --adopt-user-record` \
         checks it against the disk, keeps it as root's copy too, and uninstalls",
    );
    Err(Stop::Refused(Refusal::RecordsDiffer))
}

/// Write `record` to both copies, root first; false if either fails.
pub fn save<M: Mac>(mac: &mut M, at: &str, record: &Record) -> bool {
    let text = render(record);
    mac.write_private(ROOT_RECORD, text.as_bytes()) && mac.write(at, text.as_bytes(), false)
}
