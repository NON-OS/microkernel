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

//! Any run of the boundary steps of the capability IPC calls, through
//! `src/syscall/microkernel/capability/message.rs` mounted unchanged over a
//! fake user memory, with the message wire and deadline of the capability
//! core under it: a message is taken only at a length the wire holds and
//! only from bytes all mapped and copied whole, a copy cut off part way
//! (a page unmapped after the check) refuses the message and writes no
//! user byte, the words of a message taken are the bytes it was given and
//! zeros past them; a message given back writes exactly the bytes that fit
//! and nothing past them, its full length answered; a landing slot is read
//! only from a 16-byte `info` that is writable, and refused past u32.

#![no_main]

use libfuzzer_sys::fuzz_target;

mod capabilities {
    pub mod calls {
        /// As capabilities::calls::Caller.
        #[derive(Clone, Debug)]
        pub struct Caller {
            pub group: u32,
            pub key: usize,
            pub tid: u32,
            pub me: std::sync::Arc<crate::process::nonos_core::ProcessControlBlock>,
        }
    }
    pub mod core {
        pub use kernel_proofs::capabilities::core_walk::core_rule::{deadline, ipc, msg_wire};
    }
}

mod process {
    pub mod nonos_core {
        /// The caller's process record; the steps only hand it on.
        #[derive(Debug)]
        pub struct ProcessControlBlock;
    }

    pub fn current_pid() -> Option<u32> {
        Some(17)
    }

    pub fn get_process(_tid: u32) -> Option<std::sync::Arc<nonos_core::ProcessControlBlock>> {
        Some(std::sync::Arc::new(nonos_core::ProcessControlBlock))
    }
}

mod time {
    pub fn monotonic_ns() -> u64 {
        1_000_000_000
    }
}

/// A user window of `LEN` bytes at `BASE`, and the one address at which a
/// copy faults after the window was checked: a page another thread unmapped.
mod usercopy {
    use std::cell::{Cell, RefCell};

    pub const BASE: u64 = 0x1_0000;
    pub const LEN: usize = 4096;

    #[derive(Debug)]
    pub struct UsercopyError;

    std::thread_local! {
        pub static MEM: RefCell<Vec<u8>> = RefCell::new(vec![0; LEN]);
        pub static CUT: Cell<Option<u64>> = const { Cell::new(None) };
    }

    pub fn inside(addr: u64, len: usize) -> bool {
        addr >= BASE && addr.checked_add(len as u64).is_some_and(|end| end <= BASE + LEN as u64)
    }

    pub fn validate_user_write(addr: u64, len: usize) -> Result<(), UsercopyError> {
        if inside(addr, len) {
            Ok(())
        } else {
            Err(UsercopyError)
        }
    }

    pub fn copy_from_user(ptr: u64, dst: &mut [u8]) -> Result<(), UsercopyError> {
        validate_user_write(ptr, dst.len())?;
        for (i, b) in dst.iter_mut().enumerate() {
            let at = ptr + i as u64;
            if CUT.get() == Some(at) {
                return Err(UsercopyError);
            }
            *b = MEM.with(|m| m.borrow()[(at - BASE) as usize]);
        }
        Ok(())
    }

    pub fn copy_to_user(ptr: u64, src: &[u8]) -> Result<(), UsercopyError> {
        validate_user_write(ptr, src.len())?;
        for (i, b) in src.iter().enumerate() {
            let at = ptr + i as u64;
            if CUT.get() == Some(at) {
                return Err(UsercopyError);
            }
            MEM.with(|m| m.borrow_mut()[(at - BASE) as usize] = *b);
        }
        Ok(())
    }
}

#[path = "../../../../src/syscall"]
mod syscall {
    pub mod microkernel {
        pub mod errnos;
        pub mod capability {
            pub mod args;
            pub mod message;

            pub mod errno_of {
                /// As capability/errno_of.rs.
                pub(in crate::syscall::microkernel::capability) const ERRNO_BADF: i64 = -9;
            }

            pub mod objects {
                /// The caller's process and key, as capability/objects.rs.
                pub(in crate::syscall::microkernel::capability) fn caller() -> Option<(u32, usize)>
                {
                    Some((7, 0x77))
                }

                /// The caller's group and key, as capability/objects.rs.
                pub(in crate::syscall::microkernel::capability) fn group_and_key(
                    _pid: u32,
                    _pcb: &crate::process::nonos_core::ProcessControlBlock,
                ) -> (u32, usize) {
                    (7, 0x77)
                }
            }

            /// The runs, inside the module the steps are seen from.
            pub mod drive {
                use super::message::{give, info_in, info_out, take, who, writable};
                use crate::capabilities::core::ipc::{Msg, MSG_WORDS};
                use crate::capabilities::core::msg_wire::MSG_BYTES;
                use crate::syscall::microkernel::errnos::{ERRNO_FAULT, ERRNO_INVAL};
                use crate::usercopy::{inside, BASE, CUT, LEN, MEM};

                fn word(b: &[u8]) -> u64 {
                    let mut w = [0u8; 8];
                    w[..b.len().min(8)].copy_from_slice(&b[..b.len().min(8)]);
                    u64::from_le_bytes(w)
                }

                /// An address as a caller could pass it: 0, at the edges of
                /// the window, inside it, or anywhere.
                fn addr(sel: u8, w: u64) -> u64 {
                    match sel % 5 {
                        0 => 0,
                        1 => BASE + w % (LEN as u64 + 80),
                        2 => (BASE + LEN as u64).wrapping_sub(w % 80),
                        3 => BASE.wrapping_sub(w % 64),
                        _ => w,
                    }
                }

                fn length(sel: u8, w: u64) -> u64 {
                    match sel % 4 {
                        0 | 1 => w % 80,
                        2 => MSG_BYTES as u64 + (w % 3),
                        _ => w,
                    }
                }

                /// Where the cut falls: none, or inside the span [at, at+n).
                fn cut_in(sel: u8, w: u64, at: u64, n: u64) -> Option<u64> {
                    (sel % 3 == 0 && n > 0).then(|| at.wrapping_add(w % n))
                }

                fn mem() -> Vec<u8> {
                    MEM.with(|m| m.borrow().clone())
                }

                fn cut_inside(at: u64, n: u64) -> bool {
                    CUT.get().is_some_and(|c| c >= at && c < at.saturating_add(n))
                }

                pub fn run(data: &[u8]) {
                    MEM.with(|m| {
                        for (i, b) in m.borrow_mut().iter_mut().enumerate() {
                            *b = (i as u8).wrapping_mul(31) ^ data.first().copied().unwrap_or(0);
                        }
                    });
                    assert!(who().is_ok_and(|c| {
                        (c.group, c.key, c.tid) == (7, 0x77, 17)
                            && std::sync::Arc::strong_count(&c.me) == 1
                    }));
                    for op in data.chunks_exact(24) {
                        let (a, b) = (word(&op[1..9]), word(&op[9..17]));
                        let (s1, s2, s3) = (op[17], op[18], op[19]);
                        let ptr = addr(s1, a);
                        let len = length(s2, b);
                        CUT.set(cut_in(s3, word(&op[20..24]), ptr, len.min(MSG_BYTES as u64)));
                        let before = mem();
                        match op[0] % 5 {
                            0 => {
                                let got = take(ptr, len);
                                assert_eq!(mem(), before, "a take wrote user memory");
                                let n = len as usize;
                                if len > MSG_BYTES as u64 {
                                    assert_eq!(got.err(), Some(ERRNO_INVAL), "length {len}");
                                } else if n > 0 && (!inside(ptr, n) || cut_inside(ptr, len)) {
                                    assert_eq!(got.err(), Some(ERRNO_FAULT), "{ptr:#x}+{n}");
                                } else {
                                    let m = got.expect("a message the wire holds");
                                    assert_eq!(m.len as usize, n);
                                    let mut full = [0u8; MSG_BYTES];
                                    if n > 0 {
                                        let at = (ptr - BASE) as usize;
                                        full[..n].copy_from_slice(&before[at..at + n]);
                                    }
                                    for (i, w) in m.words.iter().enumerate() {
                                        assert_eq!(*w, word(&full[i * 8..i * 8 + 8]), "word {i}");
                                    }
                                }
                            }
                            1 => {
                                let mut words = [0u64; MSG_WORDS];
                                for (i, w) in words.iter_mut().enumerate() {
                                    *w = a.rotate_left(i as u32 * 7) ^ b;
                                }
                                let m = Msg { words, len: op[19] };
                                let full = (op[19] as usize).min(MSG_BYTES);
                                let cap = len;
                                let n = full.min(usize::try_from(cap).unwrap_or(usize::MAX));
                                CUT.set(cut_in(s3, word(&op[20..24]), ptr, n as u64));
                                let r = give(&m, ptr, cap);
                                let after = mem();
                                if ptr == 0 || n == 0 {
                                    assert_eq!(r, Ok(full as i64));
                                    assert_eq!(after, before, "nothing asked, something written");
                                } else if !inside(ptr, n) {
                                    assert_eq!(r, Err(ERRNO_FAULT));
                                    assert_eq!(after, before);
                                } else {
                                    let at = (ptr - BASE) as usize;
                                    let mut bytes = [0u8; MSG_BYTES];
                                    for (c, w) in bytes.chunks_exact_mut(8).zip(words.iter()) {
                                        c.copy_from_slice(&w.to_le_bytes());
                                    }
                                    let upto = match CUT.get() {
                                        Some(c) if cut_inside(ptr, n as u64) => {
                                            assert_eq!(r, Err(ERRNO_FAULT));
                                            (c - ptr) as usize
                                        }
                                        _ => {
                                            assert_eq!(r, Ok(full as i64));
                                            n
                                        }
                                    };
                                    assert_eq!(&after[at..at + upto], &bytes[..upto]);
                                    assert_eq!(
                                        &after[..at],
                                        &before[..at],
                                        "written before the buffer"
                                    );
                                    assert_eq!(
                                        &after[at + upto..],
                                        &before[at + upto..],
                                        "written past what fits"
                                    );
                                }
                            }
                            2 => {
                                let r = writable(ptr, len);
                                let n = usize::try_from(len).map(|n| n.min(MSG_BYTES));
                                if ptr == 0 || len == 0 {
                                    assert_eq!(r, Ok(()));
                                } else {
                                    let n = n.expect("u64 fits usize on this host");
                                    assert_eq!(r.is_ok(), inside(ptr, n), "{ptr:#x}+{n}");
                                }
                                assert_eq!(mem(), before);
                            }
                            3 => {
                                CUT.set(cut_in(s3, word(&op[20..24]), ptr.wrapping_add(8), 8));
                                let r = info_in(ptr);
                                assert_eq!(mem(), before, "info_in wrote user memory");
                                if ptr == 0 {
                                    assert_eq!(r, Ok(0));
                                } else if !inside(ptr, 16) || cut_inside(ptr + 8, 8) {
                                    assert_eq!(r, Err(ERRNO_FAULT));
                                } else {
                                    let at = (ptr - BASE) as usize + 8;
                                    let v = word(&before[at..at + 8]);
                                    match u32::try_from(v) {
                                        Ok(slot) => assert_eq!(r, Ok(slot)),
                                        Err(_) => assert_eq!(r, Err(super::errno_of::ERRNO_BADF)),
                                    }
                                }
                            }
                            _ => {
                                CUT.set(None);
                                let landed = b as u32;
                                let r = info_out(ptr, a, landed);
                                let after = mem();
                                if ptr == 0 {
                                    assert_eq!(r, Ok(()));
                                    assert_eq!(after, before);
                                } else if inside(ptr, 16) {
                                    assert_eq!(r, Ok(()));
                                    let at = (ptr - BASE) as usize;
                                    assert_eq!(word(&after[at..at + 8]), a);
                                    assert_eq!(word(&after[at + 8..at + 16]), u64::from(landed));
                                    assert_eq!(&after[..at], &before[..at]);
                                    assert_eq!(&after[at + 16..], &before[at + 16..]);
                                } else {
                                    assert_eq!(r, Err(ERRNO_FAULT));
                                }
                            }
                        }
                    }
                    CUT.set(None);
                }
            }
        }
    }
}

fuzz_target!(|data: &[u8]| syscall::microkernel::capability::drive::run(data));
