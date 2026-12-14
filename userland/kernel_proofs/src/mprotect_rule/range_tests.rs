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

//! MkMprotect run as the kernel runs it (protect_range.rs protect) on a
//! model address space: a page the rules refuse, an executable page asked
//! to be written among them, changes nothing; each chunk changes at its own
//! address, on the frames its read found, with the call told before each
//! page of the range; a frame found changed at the change answers ENOMEM;
//! the memory of the call is taken once, before anything is read, and no
//! read takes more, so a lack of it answers ENOMEM with nothing changed.

use super::super::consts::{PROT_READ, PROT_WRITE};
use super::super::protect_chunks::CHUNK_PAGES;
use super::super::protect_range::protect;
use super::range_model::{changed, model, Model, BASE, EXEC};

const C: u64 = CHUNK_PAGES;

#[test]
fn every_chunk_changes_at_its_address_told_before_each_page() {
    let n = 2 * C + 3;
    let m = model(n, PROT_READ);
    assert_eq!(protect(&m, BASE, n, PROT_READ), Ok(()));
    assert_eq!(changed(&m), (0..n as usize).collect::<Vec<_>>());
    let mut want: Vec<usize> = (0..n as usize).collect();
    for (first, count) in [(0, C), (C, C), (2 * C, 3)] {
        let chunk = (first..first + count).map(|i| i as usize);
        want.extend(chunk.clone().chain(chunk));
    }
    assert!(*m.told.borrow() == want, "told before each page, by its place in the range");
    assert_eq!((m.views.get(), m.reads.get(), m.unchanged.get()), (1, 6, 0));
}

#[test]
fn a_refused_page_anywhere_changes_nothing() {
    let n = 2 * C + 3;
    for (bad, now, prot, errno) in [
        (0, None, PROT_READ, -12),
        (C + 1, EXEC, PROT_WRITE, -13),
        (2 * C + 2, EXEC, PROT_WRITE, -13),
    ] {
        let m = model(n, prot);
        m.pages.borrow_mut()[bad as usize].0 = now;
        assert_eq!(protect(&m, BASE, n, prot), Err(errno), "page {bad}");
        assert!(changed(&m).is_empty(), "page {bad}: W^X and all or nothing");
    }
}

#[test]
fn a_frame_changed_before_its_change_answers_enomem() {
    let n = 2 * C + 3;
    // Read 4 is the second read of chunk 1; page C + 5 then maps another frame.
    let m = Model { frame_moved_after: Some((4, (C + 5) as usize)), ..model(n, PROT_READ) };
    assert_eq!(protect(&m, BASE, n, PROT_READ), Err(-12));
    assert_eq!(changed(&m), (0..(C + 5) as usize).collect::<Vec<_>>());
    assert_eq!(m.unchanged.get(), 1);
}

#[test]
fn the_memory_is_taken_once_before_any_read_and_its_lack_changes_nothing() {
    for n in [1, C, 3 * C + 7] {
        let m = model(n, PROT_READ);
        assert_eq!(protect(&m, BASE, n, PROT_READ), Ok(()));
        assert_eq!(m.views.get(), 1, "{n} pages: one view for every read of both passes");
        let m = Model { no_memory: true, ..model(n, PROT_READ) };
        assert_eq!(protect(&m, BASE, n, PROT_READ), Err(-12));
        assert!(m.reads.get() == 0 && changed(&m).is_empty(), "{n} pages: nothing read");
    }
}

const MPROTECT: &str = include_str!("../../../../src/syscall/microkernel/memory/mprotect.rs");

/// The kernel Space only hands each step to the paging manager: the
/// address, the count, the between and the judged frame as protect gives
/// them, so what the model runs above is what the kernel runs.
#[test]
fn the_kernel_space_hands_each_step_on_as_given() {
    for body in [
        "Option<View> {\n        View::new(pages)\n    }",
        "between: &dyn Fn(usize)) {\n        view.read(self.asid, at, count, between);\n    }",
        "Option<PageNow> {\n        view.page(i)\n    }",
        "-> usize {\n        let (span, n) = (VirtAddr::new(at), count as usize);\n        \
         reprotect_span_in_asid(self.asid, span, n, self.perms, |i| view.frame(i), between)\n    }",
        "fn between(&self, i: usize) {\n        before_page(i);\n    }",
        "let own = Own { asid, perms: page_permissions(prot) };",
        "protect(&own, start, pages, prot).map_or_else(|errno| errno, |()| 0)",
    ] {
        assert!(MPROTECT.contains(body), "{body}");
    }
}
