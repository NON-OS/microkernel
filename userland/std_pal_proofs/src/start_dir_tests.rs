// NONOS Operating System (AGPL-3.0-or-later)
//! The start rule of std (pal/nonos/start_dir.rs): a rooted start with no
//! cwd= starts in its root; a cwd= wins, so no root is asked for; without
//! IPC MkFileRoot is never asked; a failure of MkFileRoot or a root past
//! the C library start buffer leaves the start in "/" as before.

use crate::start_dir::start_dir;

const ROOT: &[u8] = b"/tmp/cc-test/1.2";

fn words(w: &[&str]) -> Vec<Vec<u8>> {
    w.iter().map(|s| s.as_bytes().to_vec()).collect()
}

/// MkFileRoot as the kernel answers it (process/file_root.rs): the root
/// written and its length, or ERANGE for a buffer too short.
fn rooted(asks: &mut u32) -> impl FnMut(&mut [u8]) -> i64 + '_ {
    move |buf| {
        *asks += 1;
        if ROOT.len() > buf.len() {
            return -34;
        }
        buf[..ROOT.len()].copy_from_slice(ROOT);
        ROOT.len() as i64
    }
}

#[test]
fn a_rooted_start_with_no_cwd_starts_in_its_root() {
    for header in [words(&[]), words(&["env=K=V"])] {
        let mut asks = 0;
        let dir = start_dir(&header, || true, rooted(&mut asks));
        assert_eq!(dir.as_deref(), Some(ROOT), "{header:?}");
        assert_eq!(asks, 1);
    }
}

#[test]
fn a_cwd_in_the_header_wins() {
    let (mut checks, mut asks) = (0, 0);
    let header = words(&["cwd=/a", "env=K=V", "cwd=/work"]);
    let dir = start_dir(
        &header,
        || {
            checks += 1;
            true
        },
        rooted(&mut asks),
    );
    assert_eq!(dir, None, "the cwd= words of the header, applied by args/nonos.rs");
    assert_eq!((checks, asks), (0, 0), "nothing asked of the kernel");
}

#[test]
fn without_ipc_mk_file_root_is_never_asked() {
    let mut asks = 0;
    assert_eq!(start_dir(&words(&["env=K=V"]), || false, rooted(&mut asks)), None);
    assert_eq!(asks, 0, "MkFileRoot asked without IPC");
}

#[test]
fn a_failed_or_odd_answer_leaves_the_start_as_before() {
    // Unrooted, EPERM, ESRCH, ERANGE, past the buffer, not absolute.
    for (answer, writes) in
        [(0, &b""[..]), (-1, ROOT), (-3, ROOT), (-34, ROOT), (256, ROOT), (5, &b"tmp/x"[..])]
    {
        let dir = start_dir(
            &[],
            || true,
            |buf: &mut [u8]| {
                buf[..writes.len()].copy_from_slice(writes);
                answer
            },
        );
        assert_eq!(dir, None, "an answer of {answer}");
    }
}

#[test]
fn a_root_is_asked_into_the_c_library_start_buffer() {
    // crt1.c __nonos_start_cwd holds 256 bytes with its NUL: both libraries
    // take a root of 255 bytes and leave a longer one, which MkFileRoot
    // refuses with ERANGE, as before.
    for (len, taken) in [(255, true), (256, false)] {
        let long: Vec<u8> =
            core::iter::once(b'/').chain(core::iter::repeat_n(b'a', len - 1)).collect();
        let dir = start_dir(
            &[],
            || true,
            |buf: &mut [u8]| {
                if long.len() > buf.len() {
                    return -34;
                }
                buf[..long.len()].copy_from_slice(&long);
                long.len() as i64
            },
        );
        assert_eq!(dir.is_some(), taken, "a root of {len} bytes");
    }
}
