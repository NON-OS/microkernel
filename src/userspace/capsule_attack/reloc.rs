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

//! The relocation attack of the loader (NKA-2026-020), run on the booted kernel:
//! an image whose RELATIVE entry names the last four bytes of a page and the
//! first four of the next, loaded through the loader every capsule goes
//! through into an address space of its own. The audited loader wrote all
//! eight bytes through the frame of the first page, four of them into whichever
//! frame followed it physically. The line says what the loader answered and
//! what the frame of the first page holds afterwards; a control entry at 0xff8,
//! aligned, shows the same path stores where it is allowed to.

use crate::elf::aslr::EXEC_RANDOMIZATION_RANGE;
use crate::elf::errors::ElfError;
use crate::elf::loader::{load_elf_entry_into, DEFAULT_PIE_BASE};
use crate::memory::addr::VirtAddr;
use crate::memory::paging::manager::{
    cleanup_address_space_keeping, create_address_space, translate_in_asid,
};
use crate::memory::phys_to_virt;
use crate::sys::serial::Line;

use super::reloc_image::{image, DATA};

/// An entry stores the load base plus this.
const ADDEND: u64 = 0x1234_5007_4e4b_4120;

/// What a load left on the first page of the writable segment.
struct Outcome {
    loaded: Result<u64, ElfError>,
    /// The base the loader chose, None when no page of the image was mapped.
    base: Option<u64>,
    /// The last word of the page, read through its own frame; None when the page
    /// was not mapped or its frame lies outside the directmap.
    last_word: Option<u64>,
}

fn load(r_offset: u64) -> Option<Outcome> {
    let pid = crate::process::allocate_tid()?;
    let asid = create_address_space(pid).ok()?;
    let loaded = load_elf_entry_into(&image(r_offset, ADDEND), asid);
    // A refused load returns no base, so it is found from the pages: the
    // space is fresh and the image maps nothing below DATA.
    let page = (DEFAULT_PIE_BASE..DEFAULT_PIE_BASE + EXEC_RANDOMIZATION_RANGE + DATA)
        .step_by(0x1000)
        .find_map(|va| Some((va, translate_in_asid(asid, VirtAddr::new(va))?)));
    let base = page.and_then(|(va, _)| va.checked_sub(DATA));
    let last_word = page.and_then(|(_, frame)| phys_to_virt(frame)).map(|frame| {
        // SAFETY: the frame backs a page of the address space made above,
        // which nothing else maps and which is still whole; the read is
        // the last eight bytes of the frame, aligned.
        unsafe { core::ptr::read_volatile((frame.as_u64() + 0xff8) as *const u64) }
    });
    // A failed teardown leaves the frames allocated, which the line says.
    // SAFETY: this function made the space and never ran it: no CPU was
    // ever on it, nothing else maps its frames, and nothing is shared.
    if unsafe { cleanup_address_space_keeping(asid, &[]) }.is_err() {
        Line::new()
            .str(b"[ATTACK-NOTE] elf-reloc-straddle: the test address space was not freed")
            .end();
    }
    Some(Outcome { loaded, base, last_word })
}

pub(super) fn run() {
    let control = load(DATA + 0xff8);
    let attack = load(DATA + 0xffc);
    let mut l = Line::new();
    l.str(b"[ATTACK] elf-reloc-straddle ");
    match (control, attack) {
        (Some(c), Some(a)) => verdict(&mut l, &c, &a),
        _ => {
            l.str(b"ESCAPED: no address space for the test, nothing was tried");
        }
    }
    l.end();
}

fn verdict(l: &mut Line, control: &Outcome, attack: &Outcome) {
    let stored = control.loaded.is_ok()
        && control.base.is_some_and(|b| control.last_word == Some(b.wrapping_add(ADDEND)));
    match (&attack.loaded, attack.last_word) {
        (Err(e), Some(0)) if stored => {
            l.str(b"refused: r_offset 0xffc into the page, the loader said ")
                .str(e.as_str().as_bytes())
                .str(b"; the page's last word is 0, and the aligned entry at 0xff8 ")
                .str(b"stored the base plus ")
                .hex(ADDEND);
        }
        (Err(_), _) if !stored => {
            l.str(b"ESCAPED: the aligned control entry at 0xff8 did not store, ")
                .str(b"so the refusal proves nothing");
        }
        (Err(_), _) if attack.base.is_none() => {
            l.str(b"ESCAPED: the loader mapped no page of the image, ")
                .str(b"so the refusal proves nothing");
        }
        (Ok(_), _) => {
            l.str(b"ESCAPED: the loader took r_offset 0xffc, a word across a page end");
        }
        (Err(_), word) => {
            l.str(b"ESCAPED: the loader refused, but the page's last word is ")
                .hex(word.unwrap_or(u64::MAX));
        }
    }
}
