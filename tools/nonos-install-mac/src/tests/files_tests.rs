// NONOS Operating System (AGPL-3.0-or-later)
//! The installer files never follow a link: a link as the file, or
//! anywhere above it, is refused for writing, reading, the log and making
//! folders; a write replaces the file whole through a new one renamed over
//! it; a relative path or one with .. is refused.

use crate::files::{append, make_dir, read, read_at_most, write, write_private};
use std::io::Write;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::PathBuf;

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("nonos-files-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    // the temporary directory of macOS is under /var, itself a link to /private.
    std::fs::canonicalize(&d).unwrap()
}

#[test]
fn a_plain_path_is_written_whole_and_read_back() {
    let d = scratch("plain");
    let f = d.join("record.txt");
    assert!(write(&f, b"one", false, None) && write(&f, b"two", true, None));
    assert_eq!(read(&f).unwrap(), b"two");
    assert_eq!(std::fs::metadata(&f).unwrap().permissions().mode() & 0o777, 0o755);
    let left: Vec<_> = std::fs::read_dir(&d).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(left.len(), 1, "no new file left beside it: {left:?}");
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn a_link_as_the_file_or_above_it_is_never_followed() {
    let d = scratch("links");
    let elsewhere = d.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    std::fs::write(elsewhere.join("victim"), b"keep").unwrap();
    symlink(elsewhere.join("victim"), d.join("record.txt")).unwrap();
    assert!(!write(&d.join("record.txt"), b"evil", false, None));
    assert!(read(&d.join("record.txt")).is_none());
    assert!(append(&d.join("record.txt"), None).is_none());
    symlink(&elsewhere, d.join("Logs")).unwrap();
    assert!(!write(&d.join("Logs/new.log"), b"evil", false, None));
    assert!(append(&d.join("Logs/new.log"), None).is_none());
    assert!(!make_dir(&d.join("Logs/sub"), None));
    assert_eq!(std::fs::read(elsewhere.join("victim")).unwrap(), b"keep");
    assert!(!elsewhere.join("new.log").exists());
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn folders_are_made_and_a_relative_or_dotted_path_is_refused() {
    let d = scratch("dirs");
    assert!(make_dir(&d.join("Library/Logs"), None) && d.join("Library/Logs").is_dir());
    assert!(write(&d.join("Library/Logs/x.log"), b"1", false, None));
    assert!(!write(std::path::Path::new("relative/x"), b"1", false, None));
    assert!(!write(&d.join("Library/../Library/Logs/y.log"), b"1", false, None));
    assert!(read(&d.join("Library/Logs/x.log")).is_some());
    std::fs::remove_dir_all(&d).unwrap();
}

/// Under sudo, folders and files made in the home of the person are theirs, and
/// the folders are closed to others (0700); without a person, folders are
/// 0755 as before. Run as root, as the installer is, the person is uid 501
/// gid 20 (the first account of macOS and staff); unprivileged, this process
/// own ids, the one owner fchown lets it give.
#[test]
fn what_is_made_for_a_person_is_theirs_and_closed_to_others() {
    use std::os::unix::fs::MetadataExt;
    let d = scratch("owner");
    // SAFETY: getuid and getgid only read the ids of this process.
    let ids = unsafe { (libc::getuid(), libc::getgid()) };
    let person = if ids.0 == 0 { (501, 20) } else { ids };
    let me = Some(person);
    assert!(make_dir(&d.join("Library/Logs"), me));
    for dir in ["Library", "Library/Logs"] {
        let m = std::fs::metadata(d.join(dir)).unwrap();
        assert_eq!(m.mode() & 0o777, 0o700, "{dir}");
        assert_eq!((m.uid(), m.gid()), person, "{dir}");
    }
    assert!(write(&d.join("Library/Logs/r.txt"), b"1", false, me));
    assert!(append(&d.join("Library/Logs/n.log"), me).is_some());
    for f in ["Library/Logs/r.txt", "Library/Logs/n.log"] {
        let m = std::fs::metadata(d.join(f)).unwrap();
        assert_eq!((m.uid(), m.gid()), person, "{f}");
    }
    assert!(make_dir(&d.join("Shared/x"), None));
    assert_eq!(std::fs::metadata(d.join("Shared")).unwrap().mode() & 0o777, 0o755);
    std::fs::remove_dir_all(&d).unwrap();
}

/// root copy of the record: the file 0600, in a folder made 0700, both
/// this process user alone.
#[test]
fn a_private_write_is_for_this_user_alone() {
    use std::os::unix::fs::MetadataExt;
    let d = scratch("private");
    let f = d.join("db/nonos-install/install-record.txt");
    assert!(write_private(&f, b"volume x\n"));
    // SAFETY: geteuid only reads this process id.
    let me = unsafe { libc::geteuid() };
    let file = std::fs::metadata(&f).unwrap();
    let dir = std::fs::metadata(f.parent().unwrap()).unwrap();
    assert_eq!((file.mode() & 0o777, file.uid()), (0o600, me));
    assert_eq!((dir.mode() & 0o777, dir.uid()), (0o700, me));
    std::fs::remove_dir_all(&d).unwrap();
}

/// Off macOS there is no mount source to hold a folder to, so a write that
/// must land on a named volume is refused rather than made unchecked.
#[cfg(not(target_os = "macos"))]
#[test]
fn a_checked_write_is_refused_where_the_mount_source_cannot_be_read() {
    let d = scratch("checked");
    assert!(!crate::files::write_on("disk3s9", &d.join("boot.bin"), b"x", false));
    assert!(!d.join("boot.bin").exists());
    std::fs::remove_dir_all(&d).unwrap();
}

/// root copy of the record at its real path, walked as on a Mac: /var is
/// a link to private/var there, and the walk follows no link, so a record
/// under /var would never be written or read.
#[test]
fn roots_record_path_holds_on_a_mac_whose_var_is_a_link() {
    let d = scratch("macroot");
    std::fs::create_dir_all(d.join("private/var/db")).unwrap();
    symlink("private/var", d.join("var")).unwrap();
    crate::files_at::ROOT.with(|r| *r.borrow_mut() = Some(d.clone()));
    let path = std::path::Path::new(crate::records::ROOT_RECORD);
    let wrote = write_private(path, b"volume x\n");
    let back = read(path);
    let through = write_private(std::path::Path::new("/var/db/nonos-install/r.txt"), b"x");
    crate::files_at::ROOT.with(|r| *r.borrow_mut() = None);
    assert!(wrote, "{} is written on a Mac's layout", crate::records::ROOT_RECORD);
    assert_eq!(back.as_deref(), Some(&b"volume x\n"[..]));
    assert!(!through, "a path through /var never is");
    assert!(d.join("private/var/db/nonos-install/install-record.txt").is_file());
    std::fs::remove_dir_all(&d).unwrap();
}

/// The log, opened by root in the Library of the person: a hard link the person
/// put there to a file of root is refused, and that file is neither
/// written nor given to the person. A log the person already owns, with one
/// name, is appended to; one this run makes is theirs.
#[test]
fn a_hard_link_to_a_file_of_roots_is_never_appended_to_or_given_away() {
    use std::os::unix::fs::MetadataExt;
    let d = scratch("hardlink");
    // SAFETY: getuid and getgid only read the ids of this process.
    let ids = unsafe { (libc::getuid(), libc::getgid()) };
    let person = if ids.0 == 0 { (501, 20) } else { (ids.0 + 1, ids.1) };
    let victim = d.join("sudoers");
    std::fs::write(&victim, b"root ALL\n").unwrap();
    let made = std::fs::metadata(&victim).map(|m| (m.uid(), m.gid())).unwrap();
    std::fs::create_dir_all(d.join("Logs")).unwrap();
    let log = d.join("Logs/nonos-install-mac.log");
    std::fs::hard_link(&victim, &log).unwrap();
    assert!(append(&log, Some(person)).is_none());
    assert_eq!(std::fs::read(&victim).unwrap(), b"root ALL\n");
    let v = std::fs::metadata(&victim).map(|m| (m.uid(), m.gid())).unwrap();
    assert_eq!(v, made, "never given away");
    // A log this run makes belongs to the person, appended to while theirs with one name.
    std::fs::remove_file(&log).unwrap();
    let me = Some(ids);
    assert!(append(&log, me).is_some_and(|mut f| f.write_all(b"one\n").is_ok()));
    assert!(append(&log, me).is_some_and(|mut f| f.write_all(b"two\n").is_ok()));
    assert_eq!(std::fs::read(&log).unwrap(), b"one\ntwo\n");
    std::fs::remove_dir_all(&d).unwrap();
}

/// The record and every other file root writes in the home of the person go
/// through a new file renamed over the name: a hard link put there to a
/// file of root is replaced, and that file is neither written nor given
/// to the person.
#[test]
fn a_write_over_a_hard_link_replaces_the_name_and_leaves_roots_file() {
    use std::os::unix::fs::MetadataExt;
    let d = scratch("hardwrite");
    // SAFETY: getuid and getgid only read the ids of this process.
    let ids = unsafe { (libc::getuid(), libc::getgid()) };
    let victim = d.join("sudoers");
    std::fs::write(&victim, b"root ALL\n").unwrap();
    let record = d.join("install-record.txt");
    std::fs::hard_link(&victim, &record).unwrap();
    assert!(write(&record, b"volume x\n", false, Some(ids)));
    assert_eq!(std::fs::read(&victim).unwrap(), b"root ALL\n");
    assert_eq!(std::fs::read(&record).unwrap(), b"volume x\n");
    let (v, r) = (std::fs::metadata(&victim).unwrap(), std::fs::metadata(&record).unwrap());
    assert_eq!((v.nlink(), r.nlink()), (1, 1));
    assert_ne!(v.ino(), r.ino());
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn a_bounded_read_takes_a_whole_regular_file_or_nothing() {
    let d = scratch("bounded");
    std::fs::write(d.join("f"), b"12345").unwrap();
    symlink(d.join("f"), d.join("link")).unwrap();
    assert_eq!(read_at_most(&d.join("f"), 5).unwrap(), b"12345");
    assert!(read_at_most(&d.join("f"), 4).is_none());
    assert!(read_at_most(&d.join("link"), 5).is_none());
    let pipe = d.join("pipe");
    assert!(std::process::Command::new("mkfifo").arg(&pipe).status().unwrap().success());
    assert!(read_at_most(&pipe, 5).is_none());
    std::fs::remove_dir_all(&d).unwrap();
}
