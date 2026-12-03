// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

use alloc::vec;
use alloc::vec::Vec;

use crate::vfs_store::{Store, StoreError};

const PID: u32 = 1;

// Create or overwrite a file with `data` through the real open/write/close path.
fn put(store: &mut Store, path: &str, data: &[u8]) {
    let fd = store.open(path, PID, true, false, true, false, true).expect("open create");
    store.write(fd, PID, data).expect("write");
    store.close(fd, PID).expect("close");
}

// Read a file's whole content back.
fn get(store: &mut Store, path: &str) -> Vec<u8> {
    let fd = store.open(path, PID, false, false, false, false, true).expect("open read");
    let data = store.read(fd, PID, 1 << 20).expect("read");
    store.close(fd, PID).expect("close");
    data
}

#[test]
fn mkdir_p_creates_missing_ancestors() {
    let mut s = Store::new();
    s.mkdir("/a/b/c", 1).unwrap();
    assert!(s.stat("/a").unwrap().1);
    assert!(s.stat("/a/b").unwrap().1);
    assert!(s.stat("/a/b/c").unwrap().1);
}

#[test]
fn mkdir_existing_is_rejected() {
    let mut s = Store::new();
    s.mkdir("/a", 1).unwrap();
    assert_eq!(s.mkdir("/a", 1), Err(StoreError::Exists));
}

#[test]
fn write_then_read_roundtrips() {
    let mut s = Store::new();
    put(&mut s, "/f", b"hello world");
    assert_eq!(get(&mut s, "/f"), b"hello world");
    assert_eq!(s.stat("/f").unwrap().0, 11);
}

#[test]
fn default_modes_are_file_644_dir_755() {
    let mut s = Store::new();
    put(&mut s, "/f", b"");
    s.mkdir("/d", 1).unwrap();
    assert_eq!(s.stat("/f").unwrap().3, 0o644);
    assert_eq!(s.stat("/d").unwrap().3, 0o755);
}

#[test]
fn chmod_readonly_blocks_writes_and_truncate() {
    let mut s = Store::new();
    put(&mut s, "/f", b"hello");
    s.chmod("/f", 0o444).unwrap();
    // A handle on a read-only file carries no write permission.
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.write(fd, PID, b"x"), Err(StoreError::AccessDenied));
    // Opening with O_TRUNC on a read-only file is refused before clearing it.
    assert_eq!(s.open("/f", PID, false, false, true, false, true), Err(StoreError::AccessDenied));
    // The content is untouched.
    assert_eq!(get(&mut s, "/f"), b"hello");
}

#[test]
fn truncate_shrinks_and_zero_grows_without_stale_data() {
    let mut s = Store::new();
    put(&mut s, "/f", b"abcdef");
    s.truncate("/f", 3).unwrap();
    assert_eq!(s.stat("/f").unwrap().0, 3);
    assert_eq!(get(&mut s, "/f"), b"abc");
    // Growing back must zero-fill, never resurrect the dropped "def".
    s.truncate("/f", 6).unwrap();
    assert_eq!(get(&mut s, "/f"), b"abc\0\0\0");
}

#[test]
fn copy_file_duplicates_content() {
    let mut s = Store::new();
    put(&mut s, "/f", b"payload");
    s.copy("/f", "/g", false, 1).unwrap();
    assert_eq!(get(&mut s, "/g"), b"payload");
    // Destination must not already exist.
    assert_eq!(s.copy("/f", "/g", false, 1), Err(StoreError::Exists));
}

#[test]
fn copy_dir_recursive_rewrites_whole_subtree() {
    let mut s = Store::new();
    s.mkdir("/d", 1).unwrap();
    put(&mut s, "/d/x", b"1");
    s.mkdir("/d/sub", 1).unwrap();
    put(&mut s, "/d/sub/y", b"2");
    s.copy("/d", "/d2", true, 1).unwrap();
    assert!(s.stat("/d2").unwrap().1);
    assert_eq!(get(&mut s, "/d2/x"), b"1");
    assert_eq!(get(&mut s, "/d2/sub/y"), b"2");
    // Original is left intact.
    assert_eq!(get(&mut s, "/d/x"), b"1");
}

#[test]
fn rmdir_refuses_nonempty_then_removes_recursively() {
    let mut s = Store::new();
    s.mkdir("/d", 1).unwrap();
    put(&mut s, "/d/x", b"1");
    s.mkdir("/d/sub", 1).unwrap();
    put(&mut s, "/d/sub/y", b"2");
    assert_eq!(s.rmdir("/d", false), Err(StoreError::NotEmpty));
    s.rmdir("/d", true).unwrap();
    assert_eq!(s.stat("/d"), Err(StoreError::NotFound));
    assert_eq!(s.stat("/d/x"), Err(StoreError::NotFound));
    assert_eq!(s.stat("/d/sub/y"), Err(StoreError::NotFound));
}

#[test]
fn unlink_reindexes_open_handles_to_the_right_file() {
    let mut s = Store::new();
    put(&mut s, "/a", b"aaa");
    put(&mut s, "/z", b"zzz");
    // Hold a handle on /z, then delete an earlier file; the handle must still
    // read /z, proving the fd file-index shift is correct.
    let fd = s.open("/z", PID, false, false, false, false, true).unwrap();
    s.unlink("/a").unwrap();
    assert_eq!(s.read(fd, PID, 1 << 20).unwrap(), b"zzz");
}

#[test]
fn directory_stat_reports_immediate_child_count() {
    let mut s = Store::new();
    s.mkdir("/c", 1).unwrap();
    put(&mut s, "/c/a", b"");
    put(&mut s, "/c/b", b"");
    s.mkdir("/c/sub", 1).unwrap();
    put(&mut s, "/c/sub/deep", b""); // not an immediate child of /c
    assert_eq!(s.stat("/c").unwrap().0, 3);
}

#[test]
fn usage_tracks_files_and_bytes() {
    let mut s = Store::new();
    assert_eq!(s.usage().0, 0);
    put(&mut s, "/f", b"hello");
    put(&mut s, "/g", b"world!");
    let (files, bytes, max) = s.usage();
    assert_eq!(files, 2);
    assert_eq!(bytes, 11);
    assert!(max >= 2048);
}

#[test]
fn sequential_writes_advance_position() {
    // The mechanism chunked client writes rely on: successive writes to one
    // handle append across the file rather than overwriting.
    let mut s = Store::new();
    let fd = s.open("/big", PID, true, false, true, false, true).unwrap();
    s.write(fd, PID, &[b'x'; 100]).unwrap();
    s.write(fd, PID, &[b'y'; 50]).unwrap();
    s.close(fd, PID).unwrap();
    assert_eq!(s.stat("/big").unwrap().0, 150);
    let data = get(&mut s, "/big");
    assert_eq!(&data[..100], &vec![b'x'; 100][..]);
    assert_eq!(&data[100..], &vec![b'y'; 50][..]);
}

#[test]
fn write_refreshes_mtime() {
    let mut s = Store::new();
    put(&mut s, "/f", b"a");
    let first = s.stat("/f").unwrap().2;
    put(&mut s, "/f", b"bb");
    let second = s.stat("/f").unwrap().2;
    assert!(second > first, "mtime should advance on write");
}

#[test]
fn rename_moves_a_file_and_replaces_an_existing_file_as_rename_2_does() {
    let mut s = Store::new();
    put(&mut s, "/a", b"data");
    s.rename("/a", "/b").unwrap();
    assert_eq!(s.stat("/a"), Err(StoreError::NotFound));
    assert_eq!(get(&mut s, "/b"), b"data");
    // A file renamed onto a file replaces it in the same step (rename_rule.rs).
    put(&mut s, "/c", b"x");
    s.rename("/b", "/c").unwrap();
    assert_eq!(s.stat("/b"), Err(StoreError::NotFound));
    assert_eq!(get(&mut s, "/c"), b"data");
}

/// POSIX's rename: a file moved onto an existing file takes its place, which is how a program
/// swaps in a new version it wrote beside the old one.
#[test]
fn a_replacing_rename_swaps_a_file_in_place() {
    let mut s = Store::new();
    put(&mut s, "/anchor", b"1 old");
    put(&mut s, "/anchor.tmp", b"2 new");
    s.rename_replacing("/anchor.tmp", "/anchor").unwrap();
    assert_eq!(s.stat("/anchor.tmp"), Err(StoreError::NotFound));
    assert_eq!(get(&mut s, "/anchor"), b"2 new");
    // Onto a name that is free it is a plain rename, and onto itself nothing.
    s.rename_replacing("/anchor", "/moved").unwrap();
    assert_eq!(get(&mut s, "/moved"), b"2 new");
    s.rename_replacing("/moved", "/moved").unwrap();
    assert_eq!(get(&mut s, "/moved"), b"2 new");
}

/// A replacing rename never takes a directory away, on either side, and a handle to another
/// file is not disturbed by the entry the rename removed.
#[test]
fn a_replacing_rename_keeps_directories_and_other_handles() {
    let mut s = Store::new();
    s.mkdir("/d", 1).unwrap();
    put(&mut s, "/d/x", b"1");
    put(&mut s, "/f", b"f");
    assert_eq!(s.rename_replacing("/f", "/d"), Err(StoreError::Exists));
    assert_eq!(s.rename_replacing("/d", "/f"), Err(StoreError::Exists));
    assert_eq!(get(&mut s, "/d/x"), b"1");
    put(&mut s, "/a", b"aaa");
    put(&mut s, "/b", b"bbb");
    put(&mut s, "/z", b"zzz");
    let fd = s.open("/z", PID, false, false, false, false, true).unwrap();
    s.rename_replacing("/a", "/b").unwrap();
    assert_eq!(s.read(fd, PID, 16).unwrap(), b"zzz", "the handle still names its own file");
    assert_eq!(s.rename_replacing("/missing", "/b"), Err(StoreError::NotFound));
}

/// POSIX's rename: a file moved onto an existing file takes its place, which is how a program
/// swaps in a new version it wrote beside the old one.
#[test]
fn a_replacing_rename_swaps_a_file_in_place() {
    let mut s = Store::new();
    put(&mut s, "/anchor", b"1 old");
    put(&mut s, "/anchor.tmp", b"2 new");
    s.rename_replacing("/anchor.tmp", "/anchor").unwrap();
    assert_eq!(s.stat("/anchor.tmp"), Err(StoreError::NotFound));
    assert_eq!(get(&mut s, "/anchor"), b"2 new");
    // Onto a name that is free it is a plain rename, and onto itself nothing.
    s.rename_replacing("/anchor", "/moved").unwrap();
    assert_eq!(get(&mut s, "/moved"), b"2 new");
    s.rename_replacing("/moved", "/moved").unwrap();
    assert_eq!(get(&mut s, "/moved"), b"2 new");
}

/// A replacing rename never takes a directory away, on either side, and a handle to another
/// file is not disturbed by the entry the rename removed.
#[test]
fn a_replacing_rename_keeps_directories_and_other_handles() {
    let mut s = Store::new();
    s.mkdir("/d", 1).unwrap();
    put(&mut s, "/d/x", b"1");
    put(&mut s, "/f", b"f");
    assert_eq!(s.rename_replacing("/f", "/d"), Err(StoreError::Exists));
    assert_eq!(s.rename_replacing("/d", "/f"), Err(StoreError::Exists));
    assert_eq!(get(&mut s, "/d/x"), b"1");
    put(&mut s, "/a", b"aaa");
    put(&mut s, "/b", b"bbb");
    put(&mut s, "/z", b"zzz");
    let fd = s.open("/z", PID, false, false, false, false, true).unwrap();
    s.rename_replacing("/a", "/b").unwrap();
    assert_eq!(s.read(fd, PID, 16).unwrap(), b"zzz", "the handle still names its own file");
    assert_eq!(s.rename_replacing("/missing", "/b"), Err(StoreError::NotFound));
}

#[test]
fn rename_rewrites_a_directory_subtree() {
    let mut s = Store::new();
    s.mkdir("/d", 1).unwrap();
    put(&mut s, "/d/x", b"1");
    s.mkdir("/d/sub", 1).unwrap();
    put(&mut s, "/d/sub/y", b"2");
    s.rename("/d", "/e").unwrap();
    assert_eq!(s.stat("/d"), Err(StoreError::NotFound));
    assert!(s.stat("/e").unwrap().1);
    assert_eq!(get(&mut s, "/e/x"), b"1");
    assert_eq!(get(&mut s, "/e/sub/y"), b"2");
}

#[test]
fn chmod_can_re_enable_writes() {
    let mut s = Store::new();
    put(&mut s, "/f", b"a");
    s.chmod("/f", 0o444).unwrap();
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.write(fd, PID, b"x"), Err(StoreError::AccessDenied));
    s.chmod("/f", 0o644).unwrap();
    let fd2 = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.write(fd2, PID, b"bb"), Ok(2));
}

#[test]
fn append_mode_writes_at_end() {
    let mut s = Store::new();
    put(&mut s, "/f", b"abc");
    let fd = s.open("/f", PID, false, false, false, true, true).unwrap();
    s.write(fd, PID, b"def").unwrap();
    s.close(fd, PID).unwrap();
    assert_eq!(get(&mut s, "/f"), b"abcdef");
}

/// O_APPEND moves writes, not reads: a handle opened to read and append reads the file from
/// the top, then its write lands after the last byte, and a second read goes on from there.
#[test]
fn an_append_handle_reads_from_the_top_and_writes_at_the_end() {
    let mut s = Store::new();
    put(&mut s, "/log", b"one\n");
    let fd = s.open("/log", PID, false, false, false, true, true).unwrap();
    assert_eq!(s.read(fd, PID, 64).unwrap(), b"one\n");
    s.write(fd, PID, b"two\n").unwrap();
    s.close(fd, PID).unwrap();
    let fd = s.open("/log", PID, false, false, false, true, true).unwrap();
    assert_eq!(s.read(fd, PID, 64).unwrap(), b"one\ntwo\n", "the second run sees the first's line");
    s.close(fd, PID).unwrap();
}

#[test]
fn read_respects_max_bytes() {
    let mut s = Store::new();
    put(&mut s, "/f", b"0123456789");
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.read(fd, PID, 4).unwrap(), b"0123");
}

#[test]
fn seek_set_moves_the_read_cursor() {
    use crate::vfs_store::SeekWhence;
    let mut s = Store::new();
    put(&mut s, "/f", b"0123456789");
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.seek(fd, PID, SeekWhence::Set, 4), Ok(4));
    assert_eq!(s.read(fd, PID, 16).unwrap(), b"456789");
}

#[test]
fn a_read_past_the_end_returns_nothing_and_keeps_the_position() {
    // seek lets a handle's position pass the end (a later write fills the
    // gap); a read from there is at end of file, not a slice out of range:
    // that panicked, ending vfs_pool for every client.
    use crate::vfs_store::SeekWhence;
    let mut s = Store::new();
    put(&mut s, "/f", b"01234567");
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.seek(fd, PID, SeekWhence::Set, 100), Ok(100));
    assert_eq!(s.read(fd, PID, 16).unwrap(), b"");
    assert_eq!(s.seek(fd, PID, SeekWhence::Cur, 0), Ok(100));
    assert_eq!(s.seek(fd, PID, SeekWhence::Set, 8), Ok(8));
    assert_eq!(s.read(fd, PID, 16).unwrap(), b"");
}

#[test]
fn seek_cur_and_end_resolve_against_position_and_length() {
    use crate::vfs_store::SeekWhence;
    let mut s = Store::new();
    put(&mut s, "/f", b"0123456789");
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    s.read(fd, PID, 3).unwrap();
    assert_eq!(s.seek(fd, PID, SeekWhence::Cur, 2), Ok(5));
    assert_eq!(s.seek(fd, PID, SeekWhence::End, -1), Ok(9));
    assert_eq!(s.read(fd, PID, 16).unwrap(), b"9");
    assert_eq!(s.seek(fd, PID, SeekWhence::End, 0), Ok(10));
}

#[test]
fn seek_before_start_is_invalid() {
    use crate::vfs_store::SeekWhence;
    let mut s = Store::new();
    put(&mut s, "/f", b"abc");
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.seek(fd, PID, SeekWhence::Set, -1), Err(StoreError::Inval));
    assert_eq!(s.seek(fd, PID, SeekWhence::End, -4), Err(StoreError::Inval));
}

#[test]
fn seek_past_eof_then_write_zero_fills_the_gap() {
    use crate::vfs_store::SeekWhence;
    let mut s = Store::new();
    put(&mut s, "/f", b"ab");
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.seek(fd, PID, SeekWhence::Set, 4), Ok(4));
    s.write(fd, PID, b"z").unwrap();
    s.close(fd, PID).unwrap();
    assert_eq!(get(&mut s, "/f"), b"ab\0\0z");
}

#[test]
fn seek_on_a_foreign_fd_is_rejected() {
    use crate::vfs_store::SeekWhence;
    let mut s = Store::new();
    put(&mut s, "/f", b"abc");
    let fd = s.open("/f", PID, false, false, false, false, true).unwrap();
    assert_eq!(s.seek(fd, 99, SeekWhence::Set, 0), Err(StoreError::BadFd));
}

/// O_EXCL: of two callers asking for the same new file, the first gets it and the second is told
/// it exists, which is what a lock file needs. The file is created empty and opened writable.
#[test]
fn an_exclusive_open_creates_once_and_then_refuses() {
    let mut s = Store::new();
    let fd = s.open_new("/run.lock", PID, false, true).expect("the first caller creates it");
    s.write(fd, PID, b"held").unwrap();
    assert_eq!(s.open_new("/run.lock", 2, false, true), Err(StoreError::Exists));
    assert_eq!(
        s.open_new("/run.lock", PID, false, true),
        Err(StoreError::Exists),
        "the holder itself cannot take it twice"
    );
    s.close(fd, PID).unwrap();
    assert_eq!(get(&mut s, "/run.lock"), b"held", "a refused open leaves the file as it was");
    s.unlink("/run.lock").unwrap();
    let fd = s.open_new("/run.lock", 2, false, true).expect("free again once removed");
    s.close(fd, 2).unwrap();
}

/// A full handle table refuses an open before any file is created, so a refused exclusive open
/// leaves no empty file that would block the next attempt.
#[test]
fn a_full_handle_table_creates_nothing() {
    let mut s = Store::new();
    put(&mut s, "/f", b"x");
    // Two owners at their share fill the table: each may hold half of it.
    let mut held = Vec::new();
    for owner in [10, 11] {
        for _ in 0..crate::vfs_store::PER_OWNER_FDS {
            held.push((s.open("/f", owner, false, false, false, false, false).unwrap(), owner));
        }
    }
    assert_eq!(s.open_new("/new", PID, false, true), Err(StoreError::Full));
    assert_eq!(s.open("/new2", PID, true, false, false, false, true), Err(StoreError::Full));
    assert_eq!(s.stat("/new").err(), Some(StoreError::NotFound));
    assert_eq!(s.stat("/new2").err(), Some(StoreError::NotFound));
    let (fd, owner) = held.pop().unwrap();
    s.close(fd, owner).unwrap();
    let fd = s.open_new("/new", PID, false, true).expect("a free handle lets it through");
    s.close(fd, PID).unwrap();
}
