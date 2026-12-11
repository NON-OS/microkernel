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

//! Version 1 packs still read and carry no page digests, version 3 is not
//! built this way, and building twice gives the same bytes.

use crate::common::vimish;
use crate::{big, with_big};
use nonos_linux_pack::{build, build_version, Index, Kind, Pack, Refused, HEADER_LEN};

#[test]
fn version_1_packs_still_read_and_carry_no_page_digests() {
    let b = big();
    let v1 = build_version(with_big(&b), 1).unwrap();
    let v2 = build(with_big(&b)).unwrap();
    assert_eq!(&v1[..8], b"NONOSPK1");
    assert_eq!(&v2[..8], b"NONOSPK2");
    let (p1, p2) = (Pack::parse(&v1).unwrap(), Pack::parse(&v2).unwrap());
    assert!(!p1.paged() && p2.paged());
    assert_eq!(p1.len(), p2.len());
    for i in 0..p1.len() {
        let (a, c) = (p1.entry(i).unwrap(), p2.entry(i).unwrap());
        assert_eq!((a.name, a.kind, a.exec, a.digest), (c.name, c.kind, c.exec, c.digest));
        assert!(a.pages.is_empty());
        if a.kind != Kind::Dir {
            assert_eq!(p1.file(&a).unwrap(), p2.file(&c).unwrap());
        }
    }
    let head = Index::data_start(&v1[..HEADER_LEN], v1.len()).unwrap();
    assert!(Index::parse(&v1[..head], v1.len()).is_ok());
    assert_eq!(build_version(vimish(), 3).err(), Some(Refused::Build));
}

#[test]
fn building_twice_gives_the_same_bytes() {
    let b = big();
    assert_eq!(build(with_big(&b)).unwrap(), build(with_big(&b)).unwrap());
}
