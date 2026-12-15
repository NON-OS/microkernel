// NONOS Operating System (AGPL-3.0-or-later)
//! The lengths of the one MkProcSpawn request (request.rs), measured before
//! anything is asked, as the C library reads the files (spawn_form.c
//! read_all): a part past 32 bits is E2BIG and is never sent cut short, an
//! empty image is ENOEXEC in every form, E2BIG first, and an empty file of
//! a signed program is ENOEXEC; the image is measured before MkLocalSign.

use super::prog_dir::Dir;
use super::start_tests::start;
use crate::fake_kernel::{MLSG, MSPN};
use crate::sys::process::request;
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
fn an_empty_file_of_a_signed_program_is_enoexec_and_never_sent() {
    for ext in ["elf", "nonos_id_cert.bin", "manifest.bin", "zk_trailer.bin"] {
        let dir = Dir::new(&format!("signed-empty-{ext}"), false, true);
        std::fs::write(dir.0.join(format!("prog.{ext}")), b"").unwrap();
        let (got, k) = start(&dir, 0x51, 0, 600);
        let e = got.expect_err("a signed program with an empty file started");
        assert_eq!(e.to_string(), "a file of the signed program is empty", "{ext} empty");
        assert!(!k.calls.contains(&MSPN), "{ext} empty, sent");
    }
}

#[test]
fn an_empty_image_is_refused_before_mklocalsign_is_asked() {
    let dir = Dir::new("local-empty", false, false);
    std::fs::write(dir.0.join("prog.elf"), b"").unwrap();
    let (got, k) = start(&dir, 0x59 | 1 << 33, 0, 600);
    assert_eq!(got.expect_err("an empty image started").to_string(), request::unsent(ENOEXEC));
    assert!(!k.calls.contains(&MLSG), "MkLocalSign asked over an empty image");
    assert!(!k.calls.contains(&MSPN));
}
