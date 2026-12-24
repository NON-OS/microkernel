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

// What MkIrqBind refuses before it takes a vector, as
// src/hardware/broker/irq/validate holds it: each refusal by name, the
// vector count bounded by the pool and the device table whatever its width,
// and only the one request shape of each kind let through.

use super::errors::IrqBindError as E;
use super::types::{IrqBindRequest, IrqError, IrqPollResult, BIND_MSI, BIND_MSIX};
use super::validate::{
    validate_intx_request, validate_msi_request, validate_msix_request, MsixHandleView,
};
use crate::arch::interrupt::broker::BROKER_VEC_COUNT;

const POOL: usize = BROKER_VEC_COUNT;

fn req(flags: u32, irq_source: u32, vector_count: u32) -> IrqBindRequest {
    IrqBindRequest { device_id: 7, claim_epoch: 3, irq_source, flags, vector_count }
}

fn table(size: u16) -> MsixHandleView {
    MsixHandleView {
        msix_present: true,
        msix_table_size: size,
        table_bar_in_range: true,
        table_bar_is_mmio: true,
        pba_bar_in_range: true,
        pba_bar_is_mmio: true,
    }
}

fn msix(r: IrqBindRequest, view: Option<MsixHandleView>, bound: bool) -> Result<(), E> {
    validate_msix_request(&r, POOL, view.as_ref(), bound)
}

#[test]
fn msix_takes_only_its_own_flag() {
    let t = Some(table(8));
    assert_eq!(msix(req(BIND_MSIX, 0, 4), t, false), Ok(()));
    assert_eq!(msix(req(0, 0, 4), t, false), Err(E::UnsupportedFlags));
    assert_eq!(msix(req(BIND_MSI, 0, 4), t, false), Err(E::UnsupportedFlags));
    assert_eq!(msix(req(BIND_MSIX | BIND_MSI, 0, 4), t, false), Err(E::UnsupportedFlags));
    for bit in 2..32 {
        assert_eq!(msix(req(BIND_MSIX | 1 << bit, 0, 4), t, false), Err(E::UnsupportedFlags));
    }
}

#[test]
fn msix_counts_stay_inside_the_pool_and_the_table() {
    let wide = Some(table(u16::MAX));
    assert_eq!(msix(req(BIND_MSIX, 0, 0), wide, false), Err(E::BadVectorCount));
    assert_eq!(msix(req(BIND_MSIX, 0, POOL as u32), wide, false), Ok(()));
    assert_eq!(msix(req(BIND_MSIX, 0, POOL as u32 + 1), wide, false), Err(E::BadVectorCount));
    // Counts whose low 16 bits are small are still past the pool.
    for n in [0x1_0001u32, 0x1_0000, 0x10_0004, u32::MAX] {
        assert_eq!(msix(req(BIND_MSIX, 0, n), Some(table(8)), false), Err(E::BadVectorCount));
    }
    let small = Some(table(4));
    assert_eq!(msix(req(BIND_MSIX, 0, 4), small, false), Ok(()));
    assert_eq!(msix(req(BIND_MSIX, 0, 5), small, false), Err(E::BadVectorCount));
    assert_eq!(msix(req(BIND_MSIX, 0, 1), Some(table(0)), false), Err(E::BadVectorCount));
}

#[test]
fn msix_needs_a_device_with_a_live_table() {
    let r = req(BIND_MSIX, 0, 2);
    assert_eq!(msix(r, None, false), Err(E::NoDeviceHandle));
    assert_eq!(msix(r, Some(MsixHandleView::no_msix()), false), Err(E::NoMsixCap));
    let bad: [fn(&mut MsixHandleView); 4] = [
        |v| v.table_bar_in_range = false,
        |v| v.table_bar_is_mmio = false,
        |v| v.pba_bar_in_range = false,
        |v| v.pba_bar_is_mmio = false,
    ];
    for spoil in bad {
        let mut v = table(8);
        spoil(&mut v);
        assert_eq!(msix(r, Some(v), false), Err(E::BadMsixBar));
    }
}

#[test]
fn msix_takes_no_line_and_binds_once() {
    let t = Some(table(8));
    assert_eq!(msix(req(BIND_MSIX, 1, 2), t, false), Err(E::NotDeviceIrq));
    assert_eq!(msix(req(BIND_MSIX, u32::MAX, 2), t, false), Err(E::NotDeviceIrq));
    assert_eq!(msix(req(BIND_MSIX, 0, 2), t, true), Err(E::AlreadyBound));
}

#[test]
fn msi_is_one_vector_of_a_device_that_has_it() {
    let ok = req(BIND_MSI, 0, 1);
    assert_eq!(validate_msi_request(&ok, Some(true), false), Ok(()));
    for flags in [0, BIND_MSIX, BIND_MSI | BIND_MSIX, BIND_MSI | 1 << 9] {
        assert_eq!(
            validate_msi_request(&req(flags, 0, 1), Some(true), false),
            Err(E::UnsupportedFlags)
        );
    }
    for n in [0, 2, 0x1_0001, u32::MAX] {
        assert_eq!(
            validate_msi_request(&req(BIND_MSI, 0, n), Some(true), false),
            Err(E::BadVectorCount)
        );
    }
    assert_eq!(validate_msi_request(&ok, None, false), Err(E::NoDeviceHandle));
    assert_eq!(validate_msi_request(&ok, Some(false), false), Err(E::NoMsiCap));
    assert_eq!(validate_msi_request(&req(BIND_MSI, 5, 1), Some(true), false), Err(E::NotDeviceIrq));
    assert_eq!(validate_msi_request(&ok, Some(true), true), Err(E::AlreadyBound));
}

#[test]
fn intx_is_the_device_line_with_no_vectors_asked() {
    let ok = req(0, 11, 0);
    assert_eq!(validate_intx_request(&ok, 1, 11), Ok(()));
    for flags in [BIND_MSIX, BIND_MSI, 1 << 5, u32::MAX] {
        assert_eq!(validate_intx_request(&req(flags, 11, 0), 1, 11), Err(E::UnsupportedFlags));
    }
    for n in [1, 64, u32::MAX] {
        assert_eq!(validate_intx_request(&req(0, 11, n), 1, 11), Err(E::BadVectorCount));
    }
    assert_eq!(validate_intx_request(&ok, 0, 11), Err(E::NotIntx));
    assert_eq!(validate_intx_request(&req(0, 0xFF, 0), 1, 0xFF), Err(E::NotIntx));
    assert_eq!(validate_intx_request(&req(0, 12, 0), 1, 11), Err(E::NotDeviceIrq));
    assert_eq!(validate_intx_request(&req(0, 11 + 256, 0), 1, 11), Err(E::NotDeviceIrq));
}

// Seeded requests of every shape: a request let through is always one the
// pool and the table can hold, with no line and no earlier grant.
#[test]
fn no_msix_request_outside_the_bounds_is_let_through() {
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for _ in 0..50_000 {
        let a = next();
        let b = next();
        let r = IrqBindRequest {
            device_id: a,
            claim_epoch: b,
            irq_source: if a & 1 == 0 { 0 } else { (b >> 32) as u32 },
            flags: if a & 6 == 0 { (b >> 8) as u32 } else { BIND_MSIX },
            vector_count: match a >> 61 {
                0 => (b >> 16) as u32,
                1 => 0x1_0000 | (b as u32 & 0xff),
                _ => (b >> 40) as u32 % 80,
            },
        };
        let size = (a >> 16) as u16 % 96;
        let mut view = table(size);
        view.pba_bar_is_mmio = a & 0x100 == 0 || a & 0x200 == 0;
        let bound = a & 0x400 != 0 && a & 0x800 != 0;
        if validate_msix_request(&r, POOL, Some(&view), bound).is_ok() {
            let n = r.vector_count as usize;
            assert_eq!(r.flags, BIND_MSIX);
            assert!(n >= 1 && n <= POOL && n <= usize::from(size), "{r:?} size {size}");
            assert_eq!(r.irq_source, 0);
            assert!(view.pba_bar_is_mmio && !bound);
        }
    }
}

// The grant refusals a poll, ack or unbind gives are told apart, and a poll
// carries its sequence and its overflow count apart.
#[test]
fn grant_refusals_and_a_poll_are_told_apart() {
    let all = [IrqError::UnknownGrant, IrqError::NotHolder, IrqError::PlatformError];
    for (i, a) in all.iter().enumerate() {
        for (j, b) in all.iter().enumerate() {
            assert_eq!(a == b, i == j);
        }
    }
    let p = IrqPollResult { seq: 9, overflow: 2 };
    assert_eq!((p.seq, p.overflow), (9, 2));
}
