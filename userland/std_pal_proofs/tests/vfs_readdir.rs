// NONOS Operating System (AGPL-3.0-or-later)
//! Directory entries through std: read_dir asks the file service to mark
//! the links of the caller, and a link reads as a link to its maker alone,
//! from a reply made by the shipped list handler and store.

#![feature(io_error_more)]

extern crate alloc;

use std::{io, path, str, vec};

#[path = "vfs_readdir/server.rs"]
pub mod server;
#[path = "vfs_readdir/store.rs"]
pub mod store;
#[path = "vfs_readdir/transport.rs"]
pub mod transport;
use server::protocol;

#[path = "../../../toolchain/nonos-std/sys/fs/nonos/listing.rs"]
mod listing;
use listing::Kind::{self, Dir, File, Link};

pub mod pkg {
    // The package drive holds no path here.
    pub fn rel(_: &str) -> Option<&str> {
        None
    }
}

mod sys {
    pub mod pal {
        pub mod cwd {
            pub fn get() -> std::path::PathBuf {
                "/tmp".into()
            }
        }
    }
}

use transport::{become_pid, plant_link, sent, BODY_OFF, LIST_LINKS};

/// What std read_dir keeps of `dir`, absolute, as dir.rs asks and reads it.
fn read(dir: &str) -> io::Result<Vec<(String, Kind)>> {
    let rx =
        transport::call(transport::OP_LIST, &listing::body(transport::getpid(), dir.as_ref())?)?;
    let at = if dir == "/" { "" } else { dir };
    let kids = listing::children(&rx[BODY_OFF..], at.as_bytes());
    Ok(kids.into_iter().map(|(n, k)| (n.to_owned(), k)).collect())
}

fn owned(entries: &[(&str, Kind)]) -> Vec<(String, Kind)> {
    entries.iter().map(|(n, k)| (n.to_string(), *k)).collect()
}

#[test]
fn a_link_reads_as_a_link_to_its_maker_and_as_a_file_to_another() -> io::Result<()> {
    plant_link("/tmp/l", 31);
    plant_link("/tmp/o", 32);
    plant_link("/tmp/d/m", 31);
    assert_eq!(read("/tmp")?, owned(&[("d", Dir), ("f", File), ("l", Link), ("o", File)]));
    assert_eq!(read("/tmp/d")?, owned(&[("m", Link)]));
    become_pid(32);
    assert_eq!(read("/tmp")?, owned(&[("d", Dir), ("f", File), ("l", File), ("o", Link)]));
    assert_eq!(read("/tmp/d")?, owned(&[("m", File)]));
    Ok(())
}

#[test]
fn std_asks_for_the_marks_with_the_flag_the_server_reads() -> io::Result<()> {
    read("/tmp")?;
    let mut want = 31u32.to_le_bytes().to_vec();
    want.extend_from_slice(b"\x04/tmp");
    want.push(protocol::LIST_LINKS);
    assert_eq!(sent(), [want]);
    let std_side = include_str!("../../../toolchain/nonos-std/sys/fs/nonos/transport/consts.rs");
    let server = include_str!("../../capsule_vfs/src/protocol/types.rs");
    let value = |src: &'static str, decl: &str| {
        src.lines().find_map(|l| l.strip_prefix(decl)).map(|v| v.trim_end_matches(';'))
    };
    let declared = value(std_side, "pub(crate) const LIST_LINKS: u8 = ");
    assert_eq!(declared, value(server, "pub const LIST_LINKS: u8 = "));
    assert_eq!(LIST_LINKS, protocol::LIST_LINKS);
    Ok(())
}

#[test]
fn a_mark_is_read_only_at_the_end_of_a_child_named_whole() {
    let entry = |s: &str| [&[u8::try_from(s.len()).expect("short")][..], s.as_bytes()].concat();
    let list = |names: &[&str]| names.iter().flat_map(|n| entry(n)).collect::<Vec<u8>>();
    let got = |names: &[&str]| owned_from(&list(names));
    assert_eq!(got(&["/tmp/a\0"]), owned(&[("a", Link)]));
    assert_eq!(got(&["/tmp/d/x\0"]), owned(&[("d", Dir)]), "a link below makes a directory");
    assert_eq!(got(&["/tmp/q\0", "/tmp/q/"]), owned(&[("q", Dir)]), "a directory wins");
    assert_eq!(got(&["/tmp/a\0b\0", "/tmp/c\0\0"]), owned(&[]), "a NUL in a name: none");
    let mut cut = list(&["/tmp/a\0"]);
    cut.extend_from_slice(b"\x09/tmp/b");
    assert_eq!(owned_from(&cut), owned(&[("a", Link)]), "a cut entry is dropped");
}

fn owned_from(list: &[u8]) -> Vec<(String, Kind)> {
    listing::children(list, b"/tmp").into_iter().map(|(n, k)| (n.to_owned(), k)).collect()
}

#[test]
fn a_directory_through_dotdot_is_refused_as_before() {
    let refused = read("/tmp/d/../d").expect_err("refused");
    assert_eq!(refused.kind(), io::ErrorKind::InvalidInput);
}
