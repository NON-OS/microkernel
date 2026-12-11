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
//! the slice forms of libc (libc/src/slice),
//! The grants of the broker come back by value from the argument the kernel
//! writes; every other argument is that of the caller; slices go whole.

use super::broker::*;
use super::slice::broker::*;
use super::slice::broker_hv::*;
use super::syscall::*;

fn bytes_of(words: &[u64]) -> Vec<u8> {
    words.iter().flat_map(|w| w.to_le_bytes()).collect()
}

#[test]
fn each_grant_is_read_from_its_own_argument() {
    writes(vec![(4, bytes_of(&[0x1000, 0x2000, 4096, 77]))]);
    let m = dma_map(3, 9, 4096, 2).expect("mapped");
    assert_eq!((m.user_va, m.device_addr, m.length, m.grant_id), (0x1000, 0x2000, 4096, 77));
    assert_eq!(last().1[..4], [3, 9, 4096, 2]);
    writes(vec![(5, bytes_of(&[40, 33]))]);
    let b = irq_bind(3, 9, 0, 1, 4).expect("bound");
    assert_eq!((b.grant_id, b.vector), (40, 33));
    writes(vec![(5, bytes_of(&[0x5000, 64, 12]))]);
    let o = mmio_map(3, 9, 2, 1, 0x100, 64).expect("mapped");
    assert_eq!((o.user_va, o.grant_id), (0x5000, 12));
    assert_eq!(last().1[2], (2u64 << 32) | 1, "bar and flags in one word");
    writes(vec![(3, bytes_of(&[0xABCD]))]);
    assert_eq!(pio_read(5, 0x10, 2), Ok(0xABCD));
    writes(vec![(1, [1u32, 2, 3, 0, 0, 0].iter().flat_map(|w| w.to_le_bytes()).collect())]);
    let f = boot_framebuffer(8).expect("info");
    assert_eq!((f.width, f.height, f.stride), (1, 2, 3));
    assert_eq!(last().1[2], 24, "the kernel is told the info's size");
    writes(vec![]);
}

#[test]
fn a_refused_grant_is_err_and_nothing_else() {
    answer(-1);
    assert!(dma_map(1, 1, 1, 0).is_err());
    assert!(pio_grant(1, 1, 0, 0).is_err());
    assert!(irq_poll(1).is_err());
    assert!(dma_import_surface(1, 1, 1).is_err());
    assert_eq!(hv_backdoor(1, 2), Err(-1));
    answer(0);
}

#[test]
fn slices_go_whole() {
    // SAFETY: a DeviceRecord is integers and integer arrays only, so all
    // zeros is a value of it.
    let mut recs: [DeviceRecord; 3] = unsafe { core::mem::zeroed() };
    device_list(2, &mut recs);
    assert_eq!(last(), (N_MK_DEVICE_LIST, [2, recs.as_ptr() as u64, 3, 0, 0, 0]));
    let mut words = [0u64; 32];
    hv_events(1, &mut words);
    assert_eq!(last(), (N_MK_HV_EVENTS, [1, words.as_ptr() as u64, 32, 0, 0, 0]));
    let mut msg = [0u8; MK_HV_MESSAGE_BYTES];
    hv_recv(1, &mut msg);
    assert_eq!(last().1[1], msg.as_ptr() as u64);
    hv_post(1, 0, 3, &msg[..40]);
    assert_eq!(last().1[3..5], [msg.as_ptr() as u64, 40]);
    writes(vec![(3, 99u64.to_le_bytes().to_vec())]);
    assert_eq!(irq_wait(4, 98, 10), (0, 99));
    writes(vec![]);
}
