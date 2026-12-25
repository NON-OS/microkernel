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

//! Any run of takes and frees of broker vectors, and any bind requests,
//! through the slot bitmap and the INTx, MSI and MSI-X validators of
//! `src/hardware/broker/irq` mounted by path with the x86_64 vector layout
//! they name, against a plain model of the pool: every take is the first fit
//! of the model, a free of a slot or run past the pool or past `usize` frees
//! nothing, the vectors of every run stay inside the pool, and a request let
//! through is of the one shape its kind allows, inside the pool and the
//! device table, its entries sharing at most 16 vectors, each entry torn
//! down by the grant of its own vector alone.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/arch/x86_64"]
mod arch {
    pub mod interrupt {
        #[path = "broker/vectors.rs"]
        pub mod broker;
    }
}

#[path = "../../../../src/hardware"]
mod hardware {
    pub mod broker {
        pub mod irq {
            pub mod errors;
            #[path = "bind/msix_share.rs"]
            pub mod msix_share;
            #[path = "slots/bitmap.rs"]
            pub mod slots;
            pub mod types;
            pub mod validate;

            /// The run of takes, frees and requests, inside the module
            /// the pool and validators are seen from.
            pub mod drive {
                use crate::arch::interrupt::broker::{
                    slot_of, vector_of, BROKER_VEC_COUNT, BROKER_VEC_MAX,
                };

                use super::msix_share::{entries_of, granted, vector_for, MSIX_CLAIM_MAX};
                use super::slots::{
                    free_contiguous, free_slot, try_alloc_contiguous, try_alloc_slot,
                };
                use super::types::{IrqBindRequest, IrqError, IrqPollResult, BIND_MSI, BIND_MSIX};
                use super::validate::{
                    validate_intx_request, validate_msi_request, validate_msix_request,
                    MsixHandleView,
                };

                fn word(b: &[u8]) -> u64 {
                    let mut w = [0u8; 8];
                    w[..b.len()].copy_from_slice(b);
                    u64::from_le_bytes(w)
                }

                /// A count or place as a caller could hand it: small, at the edges of the
                /// pool, or anywhere up to `usize::MAX`.
                fn place(sel: u8, w: u64) -> usize {
                    match sel % 4 {
                        0 => (w % 72) as usize,
                        1 => BROKER_VEC_COUNT - 2 + (w % 4) as usize,
                        2 => usize::MAX - (w % 72) as usize,
                        _ => w as usize,
                    }
                }

                fn first_fit(model: &[bool; 64], n: usize) -> Option<usize> {
                    if n == 0 || n > BROKER_VEC_COUNT {
                        return None;
                    }
                    (0..=BROKER_VEC_COUNT - n).find(|&b| model[b..b + n].iter().all(|t| !*t))
                }

                fn check_run(base: usize, n: usize) {
                    assert!(base + n <= BROKER_VEC_COUNT, "run {base}+{n} passes the pool");
                    let first = vector_of(base).expect("a pool slot has a vector");
                    let last = first.checked_add((n - 1) as u8).expect("a run's vectors fit a u8");
                    assert!(last <= BROKER_VEC_MAX);
                    assert_eq!(slot_of(last), Some(base + n - 1));
                }

                fn request(op: &[u8]) -> (IrqBindRequest, MsixHandleView, bool) {
                    let a = word(&op[1..9]);
                    let b = word(&op[9..17]);
                    let r = IrqBindRequest {
                        device_id: a,
                        claim_epoch: b,
                        irq_source: if op[17] & 1 == 0 { 0 } else { (b >> 32) as u32 },
                        flags: match op[17] >> 1 & 3 {
                            0 => BIND_MSIX,
                            1 => BIND_MSI,
                            2 => 0,
                            _ => (a >> 32) as u32,
                        },
                        vector_count: match op[17] >> 3 & 3 {
                            0 => u32::from(op[18]) % 72,
                            1 => 0x1_0000 | u32::from(op[18]),
                            2 => 1,
                            _ => b as u32,
                        },
                    };
                    let bits = op[19];
                    let view = MsixHandleView {
                        msix_present: bits & 1 == 0,
                        msix_table_size: u16::from_le_bytes([op[18], op[20] & 0x7]),
                        table_bar_in_range: bits & 2 == 0,
                        table_bar_is_mmio: bits & 4 == 0,
                        pba_bar_in_range: bits & 8 == 0,
                        pba_bar_is_mmio: bits & 16 == 0,
                    };
                    (r, view, bits & 32 != 0)
                }

                fn check_requests(op: &[u8]) {
                    let (r, view, bound) = request(op);
                    let n = r.vector_count as usize;
                    let handle = (op[19] & 64 == 0).then_some(view);
                    if validate_msix_request(&r, BROKER_VEC_COUNT, handle.as_ref(), bound).is_ok() {
                        assert_eq!(r.flags, BIND_MSIX);
                        assert!(n >= 1 && n <= BROKER_VEC_COUNT, "{r:?}");
                        let v = handle.expect("a request let through has a device");
                        assert!(n <= usize::from(v.msix_table_size), "{r:?} {v:?}");
                        assert!(v.msix_present && v.table_bar_in_range && v.table_bar_is_mmio);
                        assert!(v.pba_bar_in_range && v.pba_bar_is_mmio);
                        assert!(r.irq_source == 0 && !bound);
                        // The claim's vectors: at most the cap, each entry at one of
                        // them, and torn down by the grant of that vector alone.
                        let given = granted(n);
                        assert!(given >= 1 && given <= MSIX_CLAIM_MAX && given <= n);
                        for entry in 0..n {
                            let at = vector_for(entry, given);
                            assert!(at < given);
                            for g in 0..given as u16 {
                                let mine = entries_of(g, v.msix_table_size, BROKER_VEC_COUNT)
                                    .any(|e| usize::from(e) == entry);
                                assert_eq!(mine, usize::from(g) == at, "entry {entry} of {n}");
                                // The aarch64 bind programs the entries asked for only,
                                // and silences inside them.
                                let theirs = entries_of(g, v.msix_table_size, n)
                                    .any(|e| usize::from(e) == entry);
                                assert_eq!(theirs, usize::from(g) == at, "aarch64 entry {entry}");
                                assert!(
                                    entries_of(g, v.msix_table_size, n).all(|e| usize::from(e) < n)
                                );
                            }
                        }
                    }
                    let msi_present = (op[19] & 64 == 0).then_some(op[19] & 1 == 0);
                    if validate_msi_request(&r, msi_present, bound).is_ok() {
                        assert_eq!((r.flags, r.vector_count, r.irq_source), (BIND_MSI, 1, 0));
                        assert!(msi_present == Some(true) && !bound);
                    }
                    let (pin, line) = (op[20] >> 3 & 1, op[21]);
                    if validate_intx_request(&r, pin, line).is_ok() {
                        assert_eq!((r.flags, r.vector_count), (0, 0));
                        assert!(pin != 0 && line != 0xFF && r.irq_source == u32::from(line));
                    }
                }

                pub fn run(data: &[u8]) {
                    // The pool is one static: each input starts from an empty pool.
                    free_contiguous(0, BROKER_VEC_COUNT);
                    let mut model = [false; 64];
                    for op in data.chunks_exact(22) {
                        let w = word(&op[1..9]);
                        match op[0] % 5 {
                            0 => {
                                let got = try_alloc_slot();
                                assert_eq!(got, model.iter().position(|t| !*t));
                                if let Some(s) = got {
                                    check_run(s, 1);
                                    model[s] = true;
                                }
                            }
                            1 => {
                                let n = place(op[9], w);
                                let got = try_alloc_contiguous(n);
                                assert_eq!(got, first_fit(&model, n), "a run of {n}");
                                if let Some(base) = got {
                                    check_run(base, n);
                                    model[base..base + n].iter_mut().for_each(|t| *t = true);
                                }
                            }
                            2 => {
                                let base = place(op[9], w);
                                let n = place(op[10], word(&op[11..19]));
                                free_contiguous(base, n);
                                if n != 0
                                    && base
                                        .checked_add(n)
                                        .is_some_and(|end| end <= BROKER_VEC_COUNT)
                                {
                                    model[base..base + n].iter_mut().for_each(|t| *t = false);
                                }
                            }
                            3 => {
                                let idx = place(op[9], w);
                                free_slot(idx);
                                if idx < BROKER_VEC_COUNT {
                                    model[idx] = false;
                                }
                            }
                            _ => check_requests(op),
                        }
                    }
                    // What is left free is what the model holds free, slot for slot.
                    let mut left = Vec::new();
                    while let Some(s) = try_alloc_slot() {
                        assert!(
                            left.len() < BROKER_VEC_COUNT,
                            "the pool handed out more than it holds"
                        );
                        left.push(s);
                    }
                    let free: Vec<usize> = (0..BROKER_VEC_COUNT).filter(|&s| !model[s]).collect();
                    assert_eq!(left, free);
                    // A poll's refusals and counts, as the broker names them.
                    let refused =
                        [IrqError::UnknownGrant, IrqError::NotHolder, IrqError::PlatformError];
                    assert!(refused
                        .iter()
                        .all(|e| refused.iter().filter(|f| *f == e).count() == 1));
                    let p = IrqPollResult { seq: w_or(data), overflow: 0 };
                    assert_eq!(p.overflow, 0);
                    assert_eq!(p.seq, w_or(data));
                }

                fn w_or(data: &[u8]) -> u64 {
                    word(&data[..data.len().min(8)])
                }
            }
        }
    }
}

fuzz_target!(|data: &[u8]| hardware::broker::irq::drive::run(data));
