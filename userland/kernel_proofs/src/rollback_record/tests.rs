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

use super::rollback::*;
use super::rollback_rule::{read, RollbackFacts, RollbackRefusal as R};
use core::mem::offset_of;

const LOADER: &str = include_str!("../../../../nonos-bootloader/src/handoff/types/rollback.rs");

fn bytes(r: &RollbackRecord) -> [u8; ROLLBACK_LEN] {
    // SAFETY: RollbackRecord is repr(C), 24 bytes with no padding (the
    // const assertion in rollback.rs), every byte initialised.
    unsafe { core::mem::transmute_copy(r) }
}

fn good() -> RollbackRecord {
    RollbackRecord {
        index: 0x0102_0304_0506_0708,
        floor: 7,
        state: ROLLBACK_STATE_TPM,
        scheme: ROLLBACK_SCHEME_BOTH,
        version: ROLLBACK_VERSION,
        key_class: ROLLBACK_KEY_RELEASE,
        reserved: [0; 4],
    }
}

#[test]
fn the_layout_is_the_agreed_one() {
    assert_eq!(core::mem::size_of::<RollbackRecord>(), 24);
    assert_eq!(offset_of!(RollbackRecord, index), 0);
    assert_eq!(offset_of!(RollbackRecord, floor), 8);
    assert_eq!(offset_of!(RollbackRecord, state), 16);
    assert_eq!(offset_of!(RollbackRecord, scheme), 17);
    assert_eq!(offset_of!(RollbackRecord, version), 18);
    assert_eq!(offset_of!(RollbackRecord, key_class), 19);
    assert_eq!(offset_of!(RollbackRecord, reserved), 20);
}

#[test]
fn a_well_formed_record_reads_whole() {
    let facts = read(&bytes(&good())).expect("read");
    let want =
        RollbackFacts { index: 0x0102_0304_0506_0708, floor: 7, state: 2, scheme: 3, key_class: 1 };
    assert_eq!(facts, want);
    for (state, scheme, key) in [(0, 0, 0), (1, 1, 2), (2, 2, 0)] {
        let r = RollbackRecord { state, scheme, key_class: key, ..good() };
        assert!(read(&bytes(&r)).is_ok(), "{state} {scheme} {key}");
    }
}

#[test]
fn any_other_length_is_refused() {
    let b = bytes(&good());
    assert_eq!(read(&b[..8]), Err(R::Length), "the version 1 record");
    assert_eq!(read(&b[..23]), Err(R::Length));
    let mut long = [0u8; 25];
    long[..24].copy_from_slice(&b);
    assert_eq!(read(&long), Err(R::Length));
}

#[test]
fn an_unknown_version_or_value_is_refused() {
    for version in [0, 1, 3, 0xFF] {
        assert_eq!(read(&bytes(&RollbackRecord { version, ..good() })), Err(R::Version));
    }
    assert_eq!(read(&bytes(&RollbackRecord { state: 3, ..good() })), Err(R::State));
    assert_eq!(read(&bytes(&RollbackRecord { scheme: 4, ..good() })), Err(R::Scheme));
    assert_eq!(read(&bytes(&RollbackRecord { key_class: 3, ..good() })), Err(R::KeyClass));
}

#[test]
fn every_reserved_byte_must_be_zero() {
    for at in 0..4 {
        let mut reserved = [0u8; 4];
        reserved[at] = 1;
        assert_eq!(read(&bytes(&RollbackRecord { reserved, ..good() })), Err(R::Reserved), "{at}");
    }
}

#[test]
fn the_loader_writes_version_two() {
    let text: String = LOADER.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(text.contains("scheme,version:ROLLBACK_VERSION,key_class,reserved:[0;4],}"));
    let loader = RollbackRecord {
        index: 9,
        floor: 7,
        state: 2,
        scheme: 3,
        version: ROLLBACK_VERSION,
        key_class: 1,
        reserved: [0; 4],
    };
    assert!(read(&bytes(&loader)).is_ok(), "what the loader sends today is accepted");
}

const SHADOW: &str = include_str!("../../../../src/fs/blockfs_volume/floor_shadow.rs");
const API: &str = include_str!("../../../../src/boot/handoff/api/rollback.rs");

#[test]
fn the_kernel_reads_the_record_only_through_the_rule() {
    let api: String = API.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(api.contains("from_raw_parts(virtas*constu8,ROLLBACK_LEN)"));
    assert!(api.contains("Some(read(bytes))"));
    let shadow: String = SHADOW.chars().filter(|c| !c.is_whitespace()).collect();
    assert!(shadow.contains(
        "matchcrate::boot::handoff::api::rollback_facts()?{Ok(facts)=>Some(facts.index),"
    ));
    assert!(!shadow.contains("read_unaligned"), "no second reader of the record");
}
