// NONOS Operating System (AGPL-3.0-or-later)
//! Symbolic links through std: symlink and read_link send the requests the
//! file service parses, and each refusal of its link store reads as the
//! kind the unix std gives the same errno.

#![feature(io_error_more)]

extern crate alloc;

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::{io, path, str, vec};

#[path = "vfs_links/server.rs"]
mod server;

// capsule_vfs/src/pkg/mod.rs, for the read-only roots the link handler names.
mod pkg {
    pub const ROOT: &str = "/pkg";
}
#[path = "vfs_links/store.rs"]
pub mod store;
#[path = "vfs_links/transport.rs"]
pub mod transport;
use server::protocol;

#[path = "../../../toolchain/nonos-std/sys/fs/nonos/ops/links.rs"]
mod links;

#[path = "vfs_links/sys.rs"]
mod sys;

use sys::fs::nonos::transport::{become_pid, calls, forge, OP_SYMLINK};

fn kind<T: std::fmt::Debug>(r: io::Result<T>) -> ErrorKind {
    r.expect_err("refused").kind()
}

#[test]
fn a_link_reads_back_its_target_as_written() -> io::Result<()> {
    links::symlink(Path::new("/tmp/d"), Path::new("/tmp/abs"))?;
    links::symlink(Path::new("d/../f"), Path::new("/tmp/rel"))?;
    assert_eq!(links::readlink(Path::new("/tmp/abs"))?, PathBuf::from("/tmp/d"));
    assert_eq!(links::readlink(Path::new("/tmp/rel"))?, PathBuf::from("d/../f"));
    Ok(())
}

#[test]
fn the_link_path_joins_the_working_directory_and_the_target_does_not() -> io::Result<()> {
    links::symlink(Path::new("d"), Path::new("here"))?;
    assert_eq!(links::readlink(Path::new("/tmp/here"))?, PathBuf::from("d"));
    let mut sent = 31u32.to_le_bytes().to_vec();
    sent.extend_from_slice(b"\x09/tmp/here\x01d");
    assert_eq!(calls()[0], (OP_SYMLINK, sent));
    Ok(())
}

#[test]
fn a_link_outside_tmp_or_in_a_tool_tree_is_permission_denied() {
    for at in ["/etc/l", "/tmp", "/tmp/cc/l", "/tmp/rustc", "/tmp/go/x"] {
        assert_eq!(
            kind(links::symlink(Path::new("/tmp/d"), Path::new(at))),
            ErrorKind::PermissionDenied,
            "{at}"
        );
    }
}

#[test]
fn a_taken_name_or_a_missing_parent_is_refused_by_its_kind() -> io::Result<()> {
    let make = |at: &str| links::symlink(Path::new("/tmp/d"), Path::new(at));
    make("/tmp/l")?;
    assert_eq!(kind(make("/tmp/l")), ErrorKind::AlreadyExists);
    assert_eq!(kind(make("/tmp/f")), ErrorKind::AlreadyExists);
    assert_eq!(kind(make("/tmp/none/l")), ErrorKind::NotFound);
    assert_eq!(kind(make("/tmp/f/l")), ErrorKind::NotADirectory);
    Ok(())
}

#[test]
fn only_its_maker_reads_a_link() -> io::Result<()> {
    links::symlink(Path::new("/tmp/d"), Path::new("/tmp/mine"))?;
    become_pid(32);
    assert_eq!(kind(links::readlink(Path::new("/tmp/mine"))), ErrorKind::PermissionDenied);
    become_pid(31);
    assert_eq!(links::readlink(Path::new("/tmp/mine"))?, PathBuf::from("/tmp/d"));
    Ok(())
}

#[test]
fn reading_a_file_or_a_missing_name_is_refused_as_readlink_is() {
    assert_eq!(kind(links::readlink(Path::new("/tmp/f"))), ErrorKind::InvalidInput);
    assert_eq!(kind(links::readlink(Path::new("/tmp/d"))), ErrorKind::InvalidInput);
    assert_eq!(kind(links::readlink(Path::new("/tmp/none"))), ErrorKind::NotFound);
}

#[test]
fn a_target_the_wire_cannot_carry_is_refused_before_any_request() {
    let long = "a".repeat(256);
    assert_eq!(
        kind(links::symlink(Path::new(&long), Path::new("/tmp/l"))),
        ErrorKind::InvalidFilename
    );
    assert!(calls().is_empty());
    assert_eq!(kind(links::symlink(Path::new(""), Path::new("/tmp/l"))), ErrorKind::InvalidInput);
}

#[test]
fn an_empty_oversized_or_undecodable_target_reply_is_invalid_data() {
    for reply in [&b""[..], &[b'a'; 256][..], &[0xff, 0xfe][..]] {
        forge(reply);
        assert_eq!(kind(links::readlink(Path::new("/tmp/l"))), ErrorKind::InvalidData);
    }
    forge(&[b'a'; 255]);
    assert_eq!(links::readlink(Path::new("/tmp/l")).map(|t| t.as_os_str().len()).ok(), Some(255));
}

#[test]
fn a_hard_link_stays_unsupported_with_no_request() {
    assert_eq!(kind(links::link(Path::new("/tmp/f"), Path::new("/tmp/g"))), ErrorKind::Unsupported);
    assert!(calls().is_empty());
}

#[test]
fn a_link_among_the_files_of_the_image_is_refused() {
    for path in ["/usr/lib/l", "/bin/l", "/capsules/l"] {
        let made = links::symlink(Path::new("/tmp/f"), Path::new(path));
        assert_eq!(kind(made), ErrorKind::PermissionDenied, "{path}");
    }
}
