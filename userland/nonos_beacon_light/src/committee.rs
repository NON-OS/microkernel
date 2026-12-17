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

//! A sync committee: 512 BLS public keys and their aggregate, and the SSZ
//! root a state commits to.

use alloc::boxed::Box;
use alloc::vec::Vec;

use crate::ssz::{merkle, pair};

pub const COMMITTEE: usize = 512;

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct SyncCommittee {
    pub pubkeys: Box<[[u8; 48]; COMMITTEE]>,
    pub aggregate: [u8; 48],
}

impl SyncCommittee {
    pub fn root(&self) -> [u8; 32] {
        let keys: Vec<[u8; 32]> = self.pubkeys.iter().map(key_root).collect();
        pair(&merkle(keys), &key_root(&self.aggregate))
    }
}

/// A 48-byte key fills two chunks.
fn key_root(key: &[u8; 48]) -> [u8; 32] {
    let (mut left, mut right) = ([0; 32], [0; 32]);
    let (head, tail) = key.split_at(32);
    left.copy_from_slice(head);
    if let Some(r) = right.get_mut(..16) {
        r.copy_from_slice(tail);
    }
    pair(&left, &right)
}
