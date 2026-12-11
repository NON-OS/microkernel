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

//! What a guest /models/<name> reaches (NKA-2026-119): exactly the pinned
//! models, each at its volume name; the kernel kept homes and installs
//! (/h-, /li., /lp-), any other file on the volume and any name the volume
//! would refuse reach nothing.

use super::name::volume_name;
use super::pinned::all;

#[test]
fn every_pinned_model_resolves_to_its_own_name() {
    let mut n = 0;
    for p in all() {
        let path = [b"/models".as_slice(), p.name].concat();
        assert_eq!(volume_name(&path), Some(p.name), "{:?}", core::str::from_utf8(p.name));
        n += 1;
    }
    assert!(n > 0);
}

#[test]
fn nothing_unpinned_resolves() {
    let mut names: Vec<Vec<u8>> = ["h-0", "h-1234", "li.app", "lp-7", "u", "data", "wallet.vault", "x.gguf", "qwen2.5-0.5b-instruct-q4_k_m.ggu"]
        .iter()
        .map(|n| n.as_bytes().to_vec())
        .collect();
    for p in all() {
        let mut longer = p.name[1..].to_vec();
        longer.push(b'x');
        names.push(longer);
        names.push(p.name[1..p.name.len() - 1].to_vec());
    }
    for name in names {
        let path = [b"/models/".as_slice(), &name].concat();
        assert_eq!(volume_name(&path), None, "{:?}", core::str::from_utf8(&name));
    }
    for path in [b"/models".as_slice(), b"/models/", b"/models/.hidden", b"/modelsx/a"] {
        assert_eq!(volume_name(path), None);
    }
}
