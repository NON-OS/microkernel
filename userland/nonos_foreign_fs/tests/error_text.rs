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

//! The sentence a person is shown for an error: a refusal names the
//! feature it refused, in words, so the owner of the drive learns why.

use nonos_foreign_fs::FsError;

#[test]
fn a_refusal_names_its_feature_in_a_sentence() {
    let shown = FsError::Refused("a compressed NTFS file").to_string();
    assert_eq!(
        shown,
        "this drive holds a compressed NTFS file, which NONOS leaves alone rather than risk it"
    );
}

#[test]
fn every_error_reads_as_plain_words() {
    let all = [
        FsError::Device,
        FsError::NotThisFs,
        FsError::Corrupt("the boot sector"),
        FsError::Refused("an ext4 volume with inline data"),
        FsError::NoSpace,
        FsError::BadName,
        FsError::Exists,
        FsError::NotEmpty,
        FsError::NotFound,
        FsError::NotDir,
        FsError::IsDir,
    ];
    for e in all {
        let s = e.to_string();
        assert!(s.contains(' ') && !s.contains('!') && !s.contains('_'), "{e:?}: {s}");
    }
}
