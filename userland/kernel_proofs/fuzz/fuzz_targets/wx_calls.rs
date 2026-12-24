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

//! Any run of MkMmap, MkMprotect and MkMunmap calls over a window of pages,
//! through the rules of src/syscall/microkernel/memory as they ship
//! (consts.rs flags_refused, page_bits.rs and protect_rule.rs, mounted by
//! path), in the order the calls ask them. After every call no page is both
//! writable and executable, a page runs only code it held when it was
//! mapped (once writable it is never executable again), and a page of the
//! RELRO span is never writable.

#![no_main]

use libfuzzer_sys::fuzz_target;

#[path = "../../../../src/syscall/microkernel/memory"]
mod memory {
    pub mod consts;
    pub mod page_bits;
    pub mod protect_rule;

    /// The rules, as the calls of the kernel reach them.
    pub mod glue {
        use super::protect_rule::PageNow;

        pub const MAP_GUARDED: u32 = super::consts::MAP_GUARDED;
        pub const PAGE: u64 = super::consts::PAGE_SIZE as u64;

        /// MkMmap refuses these flags at this address.
        pub fn refused(addr: u64, flags: u32) -> bool {
            super::consts::flags_refused(addr, flags)
        }

        /// A named range MkMmap may map: inside user space.
        pub fn in_user(addr: u64, len: usize) -> bool {
            super::consts::is_user_space(addr, len)
        }

        /// The page bits of a protection: user, write, execute.
        pub fn bits(prot: u32) -> (bool, bool, bool) {
            let b = super::page_bits::page_bits(prot);
            (b.user, b.write, b.exec)
        }

        /// The first page and page count MkMprotect takes, or None for a
        /// call refused or answered 0 before any page is read.
        pub fn call(addr: u64, len: usize, prot: u32) -> Option<(u64, u64)> {
            super::protect_rule::call_pages(addr, len, prot).ok().flatten()
        }

        /// Whether a page of the call refuses `prot`; each is None when
        /// unmapped, else (exec, held, relro).
        pub fn any_refuses(pages: Vec<Option<(bool, bool, bool)>>, prot: u32) -> bool {
            let now = pages
                .into_iter()
                .map(|p| p.map(|(exec, held, relro)| PageNow { exec, held, relro }));
            super::protect_rule::first_refusal(now, prot).is_some()
        }
    }
}

use memory::glue::{any_refuses, bits, call, in_user, refused, MAP_GUARDED, PAGE};

const BASE: u64 = 0x40_0000;
const PAGES: usize = 8;

#[derive(Clone, Copy)]
struct Page {
    write: bool,
    exec: bool,
    relro: bool,
    held: bool,
    /// Writable at some time since it was mapped.
    written: bool,
}

fn at(pages: &[Option<Page>; PAGES], va: u64) -> Option<Page> {
    let i = va.checked_sub(BASE)? / PAGE;
    pages.get(i as usize).copied().flatten()
}

fuzz_target!(|data: &[u8]| {
    let mut pages: [Option<Page>; PAGES] = [None; PAGES];
    for op in data.chunks_exact(4) {
        let first = usize::from(op[1]) % PAGES;
        let count = 1 + usize::from(op[2]) % PAGES;
        let range = first..(first + count).min(PAGES);
        match op[0] % 4 {
            // MkMmap at a named address: refused flags or a page already
            // mapped leave the window as it was (mmap.rs any_mapped).
            0 => {
                let prot = u32::from(op[3]) | if op[3] & 0x80 != 0 { MAP_GUARDED } else { 0 };
                let addr = BASE + first as u64 * PAGE;
                let len = range.len() * PAGE as usize;
                if refused(addr, prot)
                    || !in_user(addr, len)
                    || pages[range.clone()].iter().any(Option::is_some)
                {
                    continue;
                }
                let (_, write, exec) = bits(prot & !MAP_GUARDED);
                for p in &mut pages[range] {
                    *p = Some(Page {
                        write,
                        exec,
                        relro: false,
                        held: op[3] & 0x40 != 0,
                        written: write,
                    });
                }
            }
            // MkMprotect over any start near the window and any length.
            1 => {
                let addr = BASE + first as u64 * PAGE + u64::from(op[2] & 3) * 0x800;
                let len = usize::from(op[2] >> 2) * 0x600;
                let prot = u32::from(op[3]);
                let Some((start, n)) = call(addr, len, prot) else { continue };
                let asked =
                    (0..n).map(|k| at(&pages, start + k * PAGE).map(|p| (p.exec, p.held, p.relro)));
                if any_refuses(asked.collect(), prot) {
                    continue;
                }
                let (_, write, exec) = bits(prot);
                for k in 0..n {
                    let i = ((start + k * PAGE - BASE) / PAGE) as usize;
                    let p = pages[i].as_mut().expect("a page the call was let change is mapped");
                    p.write = write;
                    p.exec = exec;
                    p.written |= write;
                }
            }
            // The loader makes a span read only and RELRO.
            2 => {
                for p in pages[range].iter_mut().flatten() {
                    if !p.write {
                        p.relro = true;
                    }
                }
            }
            _ => pages[range].iter_mut().for_each(|p| *p = None),
        }
        for p in pages.iter().flatten() {
            assert!(!(p.write && p.exec), "a page both writable and executable");
            assert!(!(p.exec && p.written), "a page written since it was mapped is executable");
            assert!(!(p.relro && p.write), "a RELRO page is writable");
        }
    }
});
