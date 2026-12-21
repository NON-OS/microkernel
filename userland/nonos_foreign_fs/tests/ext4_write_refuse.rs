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

//! The ext4 writes that cannot be held, each refused by name before the
//! volume changes: names ext4 cannot hold, a path through a file or
//! nowhere, an indexed directory, and a file larger than the free blocks.

#[path = "common/sparse.rs"]
mod sparse;

use nonos_foreign_fs::ext4::Ext4;
use nonos_foreign_fs::FsError;
use sparse::Image;

#[test]
fn a_write_that_cannot_be_held_is_refused_by_name() {
    let mut img = Image::load("ext4_1k");
    let mut v = Ext4::mount(&mut img).expect("mount");
    for bad in ["/.", "/..", "/", "/nul\0here"] {
        assert_eq!(v.write_file(bad, b"x"), Err(FsError::BadName), "{bad:?}");
    }
    assert_eq!(v.write_file(&format!("/{}", "n".repeat(256)), b"x"), Err(FsError::BadName));
    assert_eq!(v.mkdir("/big"), Err(FsError::Exists));
    assert_eq!(v.write_file("/big", b"x"), Err(FsError::IsDir));
    assert_eq!(v.write_file("/hello.txt/x", b"x"), Err(FsError::NotDir));
    assert_eq!(v.write_file("/nowhere/x", b"x"), Err(FsError::NotFound));
    assert_eq!(
        v.write_file("/big/one more", b"x"),
        Err(FsError::Refused("a write into an indexed ext4 directory"))
    );
    assert_eq!(v.write_file("/huge.bin", &vec![7u8; 20 << 20]), Err(FsError::NoSpace));
    assert_eq!(v.stat("/huge.bin"), Err(FsError::NotFound));
}
