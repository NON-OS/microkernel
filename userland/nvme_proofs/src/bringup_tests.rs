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

//! The decisions a real laptop's SSD exercises and QEMU never did, each run
//! through the driver's own code. Here the namespace taken from the active
//! namespace list; the reset, the clock, the controller served and the names
//! a failure is given are in the bringup_*_tests files beside this one.

use crate::admin::{first_active_nsid, lists_active_namespaces, FALLBACK_NSID};

pub(crate) fn ns_list(ids: &[u32]) -> [u8; 4096] {
    let mut page = [0u8; 4096];
    for (i, id) in ids.iter().enumerate() {
        page[i * 4..i * 4 + 4].copy_from_slice(&id.to_le_bytes());
    }
    page
}

#[test]
fn the_first_active_namespace_is_served_not_nsid_1() {
    assert_eq!(first_active_nsid(&ns_list(&[1, 2]), 2), Some(1));
    assert_eq!(first_active_nsid(&ns_list(&[2]), 4), Some(2), "NSID 1 deleted, 2 active");
    assert_eq!(first_active_nsid(&ns_list(&[]), 4), None, "no active namespace");
    // The broadcast id and one past NN are no namespace; the next entry is.
    assert_eq!(first_active_nsid(&ns_list(&[0xffff_ffff, 3]), 4), Some(3));
    assert_eq!(first_active_nsid(&ns_list(&[9, 3]), 4), Some(3));
    // NN of zero bounds nothing (the caller never asks then).
    assert_eq!(first_active_nsid(&ns_list(&[9]), 0), Some(9));
    // A zero ends the list, whatever follows it.
    assert_eq!(first_active_nsid(&ns_list(&[0, 5]), 8), None);
    // A full page of 1024 ids, the last the only valid one.
    let mut ids = vec![0xffff_ffffu32; 1023];
    ids.push(7);
    assert_eq!(first_active_nsid(&ns_list(&ids), 8), Some(7));
    // Any page: never panics, never answers 0, broadcast or past NN.
    let mut s = 0x1234_5678_9abc_def1u64;
    for _ in 0..20_000 {
        let mut page = [0u8; 4096];
        for b in page.iter_mut().take(64) {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            *b = s as u8;
        }
        let nn = (s >> 40) as u32 % 6;
        if let Some(id) = first_active_nsid(&page, nn) {
            assert!(id != 0 && id != 0xffff_ffff && (nn == 0 || id <= nn));
        }
    }
    // The page is read in whole entries even when cut short.
    assert_eq!(first_active_nsid(&[2, 0, 0], 4), None);
}

#[test]
fn only_a_controller_from_nvme_1_1_is_asked_for_the_list() {
    assert!(!lists_active_namespaces(0x0001_0000), "1.0 has no CNS 02h");
    assert!(lists_active_namespaces(0x0001_0100));
    assert!(lists_active_namespaces(0x0001_0400));
    assert!(lists_active_namespaces(0x0002_0000));
    assert!(lists_active_namespaces(0), "a blank VS is asked and falls back");
    assert_eq!(FALLBACK_NSID, 1);
}
