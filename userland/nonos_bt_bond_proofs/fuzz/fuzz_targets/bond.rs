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

//! Any bytes as the records a keyring hands back, each a kind octet, a
//! length octet and that many bytes. A record that reads as a bond, or as
//! this host's IRK, writes back to the very bytes it was read from. The
//! store opened over the keyring never panics, holds no more than MAX_BONDS,
//! holds each identity once, and holds only records that write back.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_bt_bond::{BondRecord, Keys, LocalIrk, MemoryKeys, Store, MAX_BONDS};
use nonos_bt_bond::{KIND_BOND, KIND_LOCAL_IRK, MEMORY_RECORDS};

fuzz_target!(|data: &[u8]| {
    let mut keys = MemoryKeys::default();
    let (mut rest, mut kept) = (data, 0);
    while let Some((&[kind, n], tail)) = rest.split_first_chunk::<2>() {
        let (bytes, next) = tail.split_at(usize::from(n).min(tail.len()));
        rest = next;
        if let Ok(r) = BondRecord::decode(bytes) {
            assert_eq!(r.encode().ok().as_ref().map(|b| &b[..]), Some(bytes), "read, then written");
        }
        if let Ok(irk) = LocalIrk::decode(bytes) {
            assert_eq!(&irk.encode()[..], bytes);
        }
        let kind = if kind & 1 == 0 { KIND_BOND } else { KIND_LOCAL_IRK };
        if kept < MEMORY_RECORDS && keys.store(kind, bytes).is_ok() {
            kept += 1;
        }
    }
    let Ok(store) = Store::open(keys) else { return };
    let bonds = store.book().bonds();
    assert!(bonds.len() <= MAX_BONDS);
    for (i, b) in bonds.iter().enumerate() {
        assert!(b.encode().is_ok(), "a kept bond that cannot be written");
        let same = |o: &BondRecord| (o.identity_type, o.identity) == (b.identity_type, b.identity);
        assert!(!bonds[i + 1..].iter().any(same), "an identity held twice");
    }
});
