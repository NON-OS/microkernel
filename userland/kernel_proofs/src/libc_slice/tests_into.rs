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
//! The out-parameter forms: the caller `&mut` goes in the argument the
//! the pointer of raw wrapper went in, the result is that of the call, and the value
//! is what the kernel wrote there.

use super::broker::{
    BootFramebufferInfo, DmaImportOut, DmaMapOut, IrqBindOut, IrqPollOut, MmioMapOut, PioGrantOut,
};
use super::slice::into::*;
use super::slice::out::out_into;
use super::slice::service::service_lookup_into;
use super::surface_registry::SurfaceDescriptor;
use super::syscall::*;

#[test]
fn the_callers_value_is_written_where_the_raw_pointer_went() {
    // SAFETY: DmaMapOut is four u64 fields; all zeros is a value.
    let mut m: DmaMapOut = unsafe { core::mem::zeroed() };
    writes(vec![(4, [9u64, 8, 7, 6].iter().flat_map(|w| w.to_le_bytes()).collect())]);
    answer(0);
    assert_eq!(dma_map_into(1, 2, 4096, 3, &mut m), 0);
    assert_eq!((m.user_va, m.grant_id), (9, 6));
    assert_eq!(last(), (N_MK_DMA_MAP, [1, 2, 4096, 3, &m as *const _ as u64, 0]));
    // SAFETY: MmioMapOut is three u64 fields; all zeros is a value.
    let mut o: MmioMapOut = unsafe { core::mem::zeroed() };
    writes(vec![]);
    mmio_map_into(1, 2, 3, 4, 5, 6, &mut o);
    assert_eq!(last().1, [1, 2, (3 << 32) | 4, 5, 6, &o as *const _ as u64]);
    let mut seq = 0u64;
    writes(vec![(3, 77u64.to_le_bytes().to_vec())]);
    irq_wait_into(5, 76, 10, &mut seq);
    assert_eq!(seq, 77);
    let mut seen = 40u64;
    writes(vec![(2, 41u64.to_le_bytes().to_vec())]);
    input_event_wait_into(seen, 5, &mut seen);
    assert_eq!((seen, last().1[..2].to_vec()), (41, vec![40, 5]));
    let mut d = SurfaceDescriptor::default();
    writes(vec![(1, 640u32.to_le_bytes().to_vec())]);
    surface_attach_into(4, &mut d);
    assert_eq!(d.width, 640);
    writes(vec![]);
}

#[test]
fn a_refusal_is_the_result_and_out_keeps_what_it_held() {
    answer(-16);
    let mut v = 5u32;
    assert_eq!(out_into(N_MK_PIO_READ, [0; 6], 3, &mut v), -16);
    assert_eq!(v, 5);
    assert_eq!(pio_read_into(1, 2, 4, &mut v), -16);
    answer(0);
}

#[test]
fn a_lookup_passes_null_for_an_output_not_wanted() {
    let mut port = 0u32;
    writes(vec![(2, 31u32.to_le_bytes().to_vec())]);
    service_lookup_into(b"svc", Some(&mut port), None);
    assert_eq!((port, last().1[3]), (31, 0));
    let mut pid = 0u32;
    writes(vec![(3, 812u32.to_le_bytes().to_vec())]);
    service_lookup_into(b"svc", None, Some(&mut pid));
    assert_eq!((pid, last().1[2]), (812, 0));
    writes(vec![]);
}

fn at<T>(x: &T) -> u64 {
    x as *const T as u64
}

#[test]
fn every_other_form_uses_the_raw_wrappers_slot() {
    // SAFETY: each out type is integer fields only; all zeros is a value of it.
    let (mut p, mut b, mut q, mut i): (PioGrantOut, IrqBindOut, IrqPollOut, DmaImportOut) =
        unsafe { core::mem::zeroed() };
    pio_grant_into(1, 2, 3, 4, &mut p);
    assert_eq!(last(), (N_MK_PIO_GRANT, [1, 2, 3, 4, at(&p), 0]));
    irq_bind_into(1, 2, 3, 4, 5, &mut b);
    assert_eq!(last(), (N_MK_IRQ_BIND, [1, 2, 3, 4, 5, at(&b)]));
    irq_poll_into(7, &mut q);
    assert_eq!(last(), (N_MK_IRQ_POLL, [7, at(&q), 0, 0, 0, 0]));
    dma_import_surface_into(1, 2, 3, &mut i);
    assert_eq!(last(), (N_MK_DMA_IMPORT_SURFACE, [1, 2, 3, at(&i), 0, 0]));
    let mut f = BootFramebufferInfo::default();
    boot_framebuffer_into(9, &mut f);
    assert_eq!(last(), (N_MK_BOOT_FRAMEBUFFER, [9, at(&f), 24, 0, 0, 0]));
    let mut r = [0u32; 4];
    hv_backdoor_into(1, 2, &mut r);
    assert_eq!(last(), (N_MK_HV_BACKDOOR, [1, 2, at(&r), 0, 0, 0]));
}
