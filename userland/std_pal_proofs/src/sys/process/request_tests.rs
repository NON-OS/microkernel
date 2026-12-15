// NONOS Operating System (AGPL-3.0-or-later)
//! The lengths of the one MkProcSpawn request (request.rs), measured before
//! anything is asked, as the C library reads the files (spawn_form.c
//! read_all): a part past 32 bits is E2BIG and is never sent cut short, an
//! empty image is ENOEXEC in every form, E2BIG first.

use super::prog_dir::Dir;
use super::start_tests::start;
use crate::fake_kernel::{self, Kernel, MSPN};
use crate::sys::process::{program, request};
use std::io::ErrorKind;

const E2BIG: i64 = -7;
const ENOEXEC: i64 = -8;
const WIDE: usize = 1 << 32;

#[test]
fn every_length_fits_32_bits_or_is_e2big() {
    let max = u32::MAX as usize;
    assert_eq!(request::lengths([5, 0, 12, 0, 4]), Ok([5, 0, 12, 0, 4]));
    assert_eq!(request::lengths([max; 5]), Ok([u32::MAX; 5]));
    for at in 0..5 {
        let mut parts = [1; 5];
        parts[at] = WIDE;
        assert_eq!(request::lengths(parts), Err(E2BIG), "part {at} past 32 bits");
    }
}

#[test]
fn an_empty_image_is_enoexec_after_e2big() {
    assert_eq!(request::lengths([0, 1, 1, 1, 1]), Err(ENOEXEC));
    assert_eq!(request::lengths([0, 0, 0, 0, 0]), Err(ENOEXEC));
    assert_eq!(request::lengths([0, 0, 0, 0, WIDE]), Err(E2BIG));
    assert_ne!(request::unsent(E2BIG), request::unsent(ENOEXEC));
}

#[test]
fn an_empty_image_is_never_sent_in_any_form() {
    // Rooted with IPC (the tool form), LocalSign (the local form), neither.
    for (held, root) in [(1 << 3, -34), (0x59 | 1 << 33, 0), (0x51, 0)] {
        let dir = Dir::new(&format!("empty-{held:x}"), false, false);
        std::fs::write(dir.0.join("prog.elf"), b"").unwrap();
        let (got, k) = start(&dir, held, root, 600);
        let e = got.expect_err("an empty image started");
        assert_eq!((e.kind(), e.to_string()), (ErrorKind::Other, request::unsent(ENOEXEC).into()));
        assert!(!k.calls.contains(&MSPN), "an empty image sent, holding {held:#x}");
    }
}

#[test]
fn a_start_blob_past_32_bits_is_never_sent_cut_short() {
    let dir = Dir::new("wide-blob", false, false);
    let tag = b"tag".to_vec();
    let held = 1 << 3 | 1 << 44;
    fake_kernel::set(Kernel { pid: 7, held, root: -34, tag, answer: 600, ..Kernel::default() });
    let p = program::read(&dir.0.join("prog"), || b"/run/child/3".to_vec()).unwrap();
    // Zeroed, so no page of it is touched.
    let blob = vec![0u8; WIDE + 1];
    let e = request::send(&p, &blob, 0x12).expect_err("a start blob past 32 bits sent");
    assert_eq!(e.to_string(), request::unsent(E2BIG));
    assert!(!fake_kernel::take().calls.contains(&MSPN), "a cut length sent");
}
