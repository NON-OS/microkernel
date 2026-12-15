// NONOS Operating System (AGPL-3.0-or-later)
//! The start of a program by std on the fake kernel: program.rs reads the
//! files and chooses the form through local_spawn.rs, and request.rs sends the
//! one request. A rooted process sends the tool form (bit 9, the root of
//! the child, the local ceiling it holds, the image alone); not rooted, the
//! local or the copy form; without IPC MkFileRoot is never asked; a
//! MkFileRoot error is its errno, with no request; a refusal is the errno
//! the kernel answered, in the line of refusal.rs, asked once. prog.elf is
//! read before prog, and prog only when prog.elf is not there.

use super::prog_dir::Dir;
use crate::fake_kernel::{self, Kernel, Sent, MFRT, MLSG, MSPN};
use crate::sys::pal::local_spawn;
use crate::sys::process::{program, refusal, request};
use std::io::{ErrorKind, Result};

const IPC: u64 = 1 << 3;
const CEILING: u64 = 0x59;
const LOCAL_SIGN: u64 = 1 << 33;
const SPAWN: u64 = 1 << 44;
const ERANGE: i64 = -34;
const ROOT: &[u8] = b"/run/child/3";

/// prog of `dir` read and sent with routes 0x12 on a kernel holding
/// `held`, answering MkFileRoot `root` and MkProcSpawn `answer`.
pub(super) fn start(dir: &Dir, held: u64, root: i64, answer: i64) -> (Result<u32>, Kernel) {
    let tag = b"tag".to_vec();
    fake_kernel::set(Kernel { pid: 7, held: held | SPAWN, root, tag, answer, ..Kernel::default() });
    let got = program::read(&dir.0.join("prog"), || ROOT.to_vec());
    (got.and_then(|p| request::send(&p, b"blob", 0x12)), fake_kernel::take())
}

fn sent(word: u32, caps: u64, manifest: &[u8], trailer: &[u8]) -> Vec<Sent> {
    let (manifest, trailer) = (manifest.to_vec(), trailer.to_vec());
    let (elf, args) = (b"image".to_vec(), b"blob".to_vec());
    vec![Sent { word, caps, elf, cert: Vec::new(), manifest, trailer, args }]
}

#[test]
fn a_rooted_process_sends_the_tool_form() {
    for (held, caps) in [(CEILING | LOCAL_SIGN, CEILING), (IPC, IPC)] {
        let dir = Dir::new(&format!("tool-{held:x}"), false, false);
        let (got, k) = start(&dir, held, ERANGE, 600);
        assert_eq!(got.ok(), Some(600));
        assert_eq!(k.sent, sent(0x12 | 1 << 9, caps, ROOT, b""), "holding {held:#x}");
        assert!(!k.calls.contains(&MLSG), "MkLocalSign asked for the tool form");
    }
    let dir = Dir::new("tool-bare", true, false);
    assert_eq!(start(&dir, IPC, ERANGE, 600).1.sent, sent(0x212, IPC, ROOT, b""));
}

#[test]
fn not_rooted_is_the_local_or_the_copy_form() {
    let dir = Dir::new("local", false, false);
    let (got, k) = start(&dir, CEILING | LOCAL_SIGN, 0, 600);
    assert_eq!((got.ok(), k.sent), (Some(600), sent(0x12, CEILING, ROOT, b"tag")));
    let (got, k) = start(&dir, CEILING, 0, 600);
    assert_eq!((got.ok(), k.sent), (Some(600), sent(0x12, 0, b"", b"")));
    // Without IPC MkFileRoot is never asked, whatever it would answer.
    let (got, k) = start(&dir, (CEILING & !IPC) | LOCAL_SIGN, ERANGE, 600);
    assert_eq!((got.ok(), k.sent), (Some(600), sent(0x12, CEILING & !IPC, ROOT, b"tag")));
    assert!(!k.calls.contains(&MFRT), "MkFileRoot asked without IPC");
}

#[test]
fn a_mk_file_root_error_is_its_errno_with_no_request() {
    let dir = Dir::new("root-error", false, false);
    for (root, kind) in
        [(-1, ErrorKind::PermissionDenied), (-3, ErrorKind::Other), (12, ErrorKind::Other)]
    {
        let (got, k) = start(&dir, CEILING | LOCAL_SIGN, root, 600);
        let e = got.expect_err("a start after a MkFileRoot error");
        assert_eq!((e.kind(), e.to_string()), (kind, "MkFileRoot refused this process".into()));
        assert!(!k.calls.contains(&MSPN) && !k.calls.contains(&MLSG), "asked on after {root}");
    }
    fake_kernel::set(Kernel { held: IPC, root: ERANGE, ..Kernel::default() });
    assert_eq!(local_spawn::file_root_asked(), -3, "no pid is ESRCH");
    assert!(!fake_kernel::take().calls.contains(&MFRT));
}

#[test]
fn a_refusal_is_its_errno_in_the_line_of_refusal_rs_asked_once() {
    let dir = Dir::new("refused", false, false);
    let kinds = [(-1, ErrorKind::PermissionDenied), (-11, ErrorKind::QuotaExceeded)];
    for (answer, kind) in kinds
        .into_iter()
        .chain([(-13, ErrorKind::PermissionDenied), (-22, ErrorKind::InvalidInput)])
    {
        let (got, k) = start(&dir, CEILING, ERANGE, answer);
        let e = got.expect_err("a refused start");
        assert_eq!((e.kind(), e.to_string()), (kind, refusal::reason(answer).into()));
        assert_eq!(k.sent, sent(0x212, CEILING, ROOT, b""), "the kernel answered {answer}");
    }
}

#[test]
fn a_signed_program_is_the_signed_form_rooted_or_not() {
    let dir = Dir::new("signed", false, true);
    let (got, k) = start(&dir, CEILING, ERANGE, -22);
    assert_eq!(got.map_err(|e| e.kind()), Err(ErrorKind::InvalidInput));
    let files = |ext: &str| format!("{ext}.bin").into_bytes();
    let (cert, manifest, trailer) =
        (files("nonos_id_cert"), files("manifest"), files("zk_trailer"));
    let (elf, args) = (b"image".to_vec(), b"blob".to_vec());
    assert_eq!(k.sent, vec![Sent { word: 0x12, caps: 0, elf, cert, manifest, trailer, args }]);
    assert!(!k.calls.contains(&MFRT), "MkFileRoot asked for a signed program");
}

#[test]
fn prog_elf_comes_first_and_only_its_absence_reads_prog() {
    let dir = Dir::new("elf-first", false, false);
    std::fs::write(dir.0.join("prog"), b"not the image").unwrap();
    assert_eq!(start(&dir, IPC, ERANGE, 600).1.sent, sent(0x212, IPC, ROOT, b""));
    let dir = Dir::new("elf-unread", true, false);
    std::fs::create_dir(dir.0.join("prog.elf")).unwrap();
    let (got, k) = start(&dir, IPC, ERANGE, 600);
    assert!(got.is_err() && !k.calls.contains(&MSPN), "a prog.elf that is a directory: {got:?}");
}
