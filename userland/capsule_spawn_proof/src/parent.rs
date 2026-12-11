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

//! The parent half: one check per line.

use std::io::Write;
use std::process::{Command, Stdio};

use crate::raw::{self, Files};

pub(super) const SELF: &str = "spawn_proof";
const BASE: &str = "/capsules/spawn_proof";
const CRYPTO: u64 = 1 << 5;

fn report(name: &str, r: Result<String, String>) {
    match r {
        Ok(detail) => println!("NONOS spawn proof PASS {name}: {detail}"),
        Err(detail) => println!("NONOS spawn proof FAIL {name}: {detail}"),
    }
}

/// Init starts this capsule before the file service; a program launched
/// from the terminal never sees that, so wait for the store to answer.
fn wait_for_store() -> Result<(), String> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    loop {
        match std::fs::metadata(format!("{BASE}.elf")) {
            Ok(_) => return Ok(()),
            Err(e) if std::time::Instant::now() >= deadline => {
                return Err(format!("the store never answered: {e}"));
            }
            Err(_) => std::thread::sleep(std::time::Duration::from_millis(250)),
        }
    }
}

pub fn run() {
    if let Err(e) = wait_for_store() {
        println!("NONOS spawn proof FAIL store: {e}");
        println!("NONOS SPAWN PROOF DONE");
        return;
    }
    // SAFETY: single-threaded here; nothing else reads the environment.
    unsafe { std::env::set_var("INHERITED", "from-parent") };
    let _ = std::fs::create_dir_all("/tmp/spawn_proof");
    report("roundtrip", roundtrip());
    report("busy", busy());
    report("inherited stdin", inherited_stdin());
    report("beyond-parent", beyond_parent());
    report("tampered", tampered());
    report("cross-thread file", cross_thread_file());
    report("thread reads a program", thread_reads_program());
    report("relative mkdir", relative_mkdir());
    report("large copy", large_copy());
    report("read_dir and remove_dir_all", dir_tree());
    report("remap part of a mapping", remap_part());
    report("mmap flags", mmap_flags());
    report("write and execute refused", write_exec_refused());
    report("detached threads", detached_threads());
    report("stack guard page", stack_guard());
    report("stdout under a slow reader", stdout_backpressure());
    report("job stop and continue", super::job_stop::check());
    report("stdout and stderr apart", super::apart::streams_apart());
    report("null stderr, piped stdout", super::stderr_ends::null_stderr());
    report("a small buffer reads a line in parts", super::small_read::parts());
    report("a child's panic on its stderr", super::stderr_ends::panic_on_stderr());
    report("file permissions, times and locks", file_meta());
    report("rename and modified time", rename_and_mtime());
    report("create_new is exclusive", create_new_exclusive());
    report("udp timeouts and options", udp_options());
    report("udp datagrams", udp_datagrams());
    report("socket2 datagrams and timeouts", socket2_datagrams());
    tcp_stream_intact();
    tcp_across_threads();
    super::local_build::run(report);
    if let Some(r) = super::tls::run() {
        report("tls handshake", r);
    }
    if let Some(r) = super::by_name::run() {
        report("connect by name", r);
    }
    println!("NONOS SPAWN PROOF DONE");
    std_tests();
    super::wasm_spec::run();
}

/// A File opened on this thread, then written and sought on another; and one
/// opened on a thread that then ends, used after on this one. Each thread is
/// a pid of its own on NONOS, so this shows the file service takes a handle
/// from any thread of the process that opened it, and closes it only when
/// the process ends, not the thread: its reaper runs at most every 2 s, so
/// the check waits past that and asks once more before using the handle.
fn cross_thread_file() -> Result<String, String> {
    use std::io::{Read, Seek, SeekFrom};
    let path = "/tmp/spawn_proof/cross_thread";
    let file = std::fs::File::create(path).map_err(|e| format!("create: {e}"))?;
    let worker = std::thread::spawn(move || -> Result<String, String> {
        let mut file = file;
        file.write_all(b"from the worker").map_err(|e| format!("write on another thread: {e}"))?;
        file.seek(SeekFrom::Start(0)).map_err(|e| format!("seek on another thread: {e}"))?;
        drop(file);
        let mut text = String::new();
        std::fs::File::open(path)
            .and_then(|mut f| f.read_to_string(&mut text))
            .map_err(|e| format!("reopen: {e}"))?;
        Ok(text)
    });
    let text = worker.join().map_err(|_| "worker panicked".to_string())??;
    if text != "from the worker" {
        return Err(format!("read back {text:?}"));
    }

    let opener = std::thread::spawn(move || std::fs::File::create(path).map_err(|e| format!("create on a worker: {e}")));
    let mut file = opener.join().map_err(|_| "opener panicked".to_string())??;
    std::thread::sleep(std::time::Duration::from_millis(2500));
    let _ = std::fs::metadata(path);
    file.write_all(b"after the opener ended").map_err(|e| format!("write after the opener ended: {e}"))?;
    file.seek(SeekFrom::Start(0)).map_err(|e| format!("seek after the opener ended: {e}"))?;
    let mut back = String::new();
    file.read_to_string(&mut back).map_err(|e| format!("read after the opener ended: {e}"))?;
    drop(file);
    let _ = std::fs::remove_file(path);
    if back == "after the opener ended" {
        Ok("opened on main and used on a worker; opened on a worker and used on main after it ended and a reap".into())
    } else {
        Err(format!("read back {back:?} after the opener ended"))
    }
}

/// A spawned thread reads a large store file, as libtest does for each test
/// it starts: the image of std_tests when present, else this program.
fn thread_reads_program() -> Result<String, String> {
    let path = if std::fs::metadata("/capsules/std_tests.elf").is_ok() {
        "/capsules/std_tests.elf"
    } else {
        "/capsules/spawn_proof.elf"
    };
    let worker = std::thread::spawn(move || -> Result<String, String> {
        let len = std::fs::metadata(path).map(|m| m.len()).map_err(|e| format!("metadata: {e:?}"))?;
        let bytes = std::fs::read(path).map_err(|e| format!("read of {len} bytes: {e:?}"))?;
        Ok(format!("{path}: metadata {len} bytes, read {}", bytes.len()))
    });
    worker.join().map_err(|_| "worker panicked".to_string())?
}

/// A directory made, entered, and a directory made in it by a relative
/// name, each step named in a failure.
fn relative_mkdir() -> Result<String, String> {
    let dir = "/tmp/spawn_proof/rel";
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).map_err(|e| format!("create_dir_all {dir}: {e:?}"))?;
    let meta = std::fs::metadata(dir).map_err(|e| format!("metadata {dir}: {e:?}"))?;
    if !meta.is_dir() {
        return Err(format!("{dir} is not a directory after creation"));
    }
    let before = std::env::current_dir().map_err(|e| format!("current_dir: {e:?}"))?;
    std::env::set_current_dir(dir).map_err(|e| format!("set_current_dir {dir}: {e:?}"))?;
    let made = std::fs::create_dir_all("bare").map_err(|e| format!("create_dir_all bare: {e:?}"));
    let seen = std::fs::metadata(format!("{dir}/bare")).map(|m| m.is_dir());
    let _ = std::env::set_current_dir(&before);
    made?;
    match seen {
        Ok(true) => Ok(format!("{dir}/bare made by a relative name")),
        other => Err(format!("{dir}/bare after creation: {other:?}")),
    }
}

/// A store file larger than one store message, copied and read back.
fn large_copy() -> Result<String, String> {
    let from = if std::fs::metadata("/capsules/std_tests.elf").is_ok() {
        "/capsules/std_tests.elf"
    } else {
        "/capsules/spawn_proof.elf"
    };
    let to = "/tmp/spawn_proof/copy.bin";
    let n = std::fs::copy(from, to).map_err(|e| format!("copy: {e:?}"))?;
    let back = std::fs::read(to).map_err(|e| format!("read back: {e:?}"))?;
    let orig = std::fs::read(from).map_err(|e| format!("read source: {e:?}"))?;
    let _ = std::fs::remove_file(to);
    if back == orig {
        Ok(format!("{n} bytes copied and read back equal"))
    } else {
        Err(format!("copied {n}, read back {} bytes that differ", back.len()))
    }
}

/// A tree with a sibling that shares its prefix: read_dir gives the
/// the entries of directory, by name, with full paths and real metadata, and
/// remove_dir_all takes the tree and leaves the sibling.
fn dir_tree() -> Result<String, String> {
    let root = "/tmp/spawn_proof/tree";
    let sibling = "/tmp/spawn_proof/tree2";
    let _ = std::fs::remove_dir_all(root);
    let _ = std::fs::remove_dir_all(sibling);
    std::fs::create_dir_all(format!("{root}/sub/deep")).map_err(|e| format!("mkdir: {e:?}"))?;
    std::fs::create_dir_all(sibling).map_err(|e| format!("mkdir sibling: {e:?}"))?;
    std::fs::write(format!("{root}/a.txt"), b"abc").map_err(|e| format!("write a.txt: {e:?}"))?;
    std::fs::write(format!("{root}/sub/deep/b.txt"), b"b").map_err(|e| format!("write b.txt: {e:?}"))?;
    let mut seen: Vec<(String, String, bool, u64)> = Vec::new();
    for entry in std::fs::read_dir(root).map_err(|e| format!("read_dir: {e:?}"))? {
        let entry = entry.map_err(|e| format!("entry: {e:?}"))?;
        let meta = entry.metadata().map_err(|e| format!("metadata: {e:?}"))?;
        seen.push((
            entry.file_name().to_string_lossy().into_owned(),
            entry.path().display().to_string(),
            meta.is_dir(),
            if meta.is_dir() { 0 } else { meta.len() },
        ));
    }
    seen.sort();
    let want = vec![
        ("a.txt".to_string(), format!("{root}/a.txt"), false, 3),
        ("sub".to_string(), format!("{root}/sub"), true, 0),
    ];
    if seen != want {
        return Err(format!("read_dir gave {seen:?}"));
    }
    std::fs::remove_dir_all(root).map_err(|e| format!("remove_dir_all: {e:?}"))?;
    if std::fs::metadata(root).is_ok() {
        return Err("the tree is still there".into());
    }
    if std::fs::metadata(sibling).is_err() {
        return Err("remove_dir_all took the sibling that shares its prefix".into());
    }
    let _ = std::fs::remove_dir_all(sibling);
    Ok("two entries with full paths and sizes; tree removed, sibling kept".into())
}

/// A child whose thread recurses past a 64 KiB stack. The overflow must stop
/// at the guard page: either the fault ends the child, or the child goes on
/// and finds its heap canary intact. A corrupted canary, or a recursion that
/// returned, fails.
fn stack_guard() -> Result<String, String> {
    use crate::overflow::{CORRUPTED, INTACT, RETURNED, SHALLOW};
    let out = Command::new(SELF)
        .arg("overflow")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("spawn: {e}"))?;
    // The verdict counts of Only the child. A child ended by a fault proves
    // nothing: an overflow that ran through the heap ends that way too.
    match out.status.code() {
        Some(INTACT) => Ok("the thread ran through its stack and faulted at the guard; the heap canary is intact".into()),
        Some(CORRUPTED) => Err("the overflow ran past the stack into the heap".into()),
        Some(RETURNED) => Err("an endless recursion returned".into()),
        Some(SHALLOW) => Err("the thread stopped before it had used its stack".into()),
        other => Err(format!("the child exited {other:?}, not with a verdict of its own")),
    }
}

/// A child writes 1 MiB to a piped stdout, four times what the kernel holds
/// for it, while this side reads nothing for three seconds. Every line must
/// arrive, in order: a full pipe makes the writer wait. Lost lines mean the
/// kernel dropped output it had told the child was written.
fn stdout_backpressure() -> Result<String, String> {
    use crate::flood::{LINE, LINES};
    use std::io::Read;
    let mut child = Command::new(SELF)
        .arg("flood")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn: {e}"))?;
    std::thread::sleep(std::time::Duration::from_secs(3));
    let mut got = Vec::with_capacity(LINES * LINE);
    child.stdout.take().ok_or("no stdout pipe")?.read_to_end(&mut got).map_err(|e| format!("read: {e}"))?;
    let status = child.wait().map_err(|e| format!("wait: {e}"))?;
    let lines: Vec<&[u8]> = got.split_inclusive(|&b| b == b'\n').collect();
    let first_wrong = (0..LINES).find(|&i| {
        lines.get(i).is_none_or(|l| l.len() != LINE || !l.starts_with(format!("{i:06}:").as_bytes()))
    });
    match (status.code(), first_wrong) {
        (Some(0), None) if lines.len() == LINES => Ok(format!("{LINES} lines, {} bytes, in order after a 3 s stall", got.len())),
        (code, Some(i)) => Err(format!("{} of {LINES} lines arrived ({} bytes); line {i} is the first missing or wrong; child exit {code:?}", lines.len(), got.len())),
        (code, None) => Err(format!("{} lines, child exit {code:?}", lines.len())),
    }
}

/// Three thousand detached threads, one after another, each with std
/// 1 MiB stack. The stack of a detached thread used to be leaked, about 3 GiB
/// here, until spawning failed for lack of memory; now each later spawn
/// frees the stacks of threads that have ended.
fn detached_threads() -> Result<String, String> {
    const N: usize = 3000;
    let (tx, rx) = std::sync::mpsc::channel::<usize>();
    for i in 0..N {
        let tx = tx.clone();
        std::thread::Builder::new()
            .spawn(move || {
                let _ = tx.send(i);
            })
            .map_err(|e| format!("spawn {i}: {e:?}"))?;
        rx.recv_timeout(std::time::Duration::from_secs(30)).map_err(|e| format!("thread {i}: {e:?}"))?;
    }
    Ok(format!("{N} detached threads spawned and ended, their stacks reused"))
}

/// What the C library does to make part of a PROT_NONE stretch writable
/// (the thread stacks of musl; there is no MkMprotect): map sixteen pages, unmap
/// the middle eight, map those eight again at their own address, write them,
/// and unmap each piece.
fn remap_part() -> Result<String, String> {
    const P: u64 = 4096;
    const READ_WRITE: u64 = 0x3;
    let base = raw::call4(raw::MMAP, 0, 16 * P, READ_WRITE, 0);
    if base <= 0 {
        return Err(format!("mmap of 16 pages: {base}"));
    }
    let base = base as u64;
    let mid = base + 4 * P;
    let rc = raw::call4(raw::MUMP, mid, 8 * P, 0, 0);
    if rc != 0 {
        return Err(format!("munmap of the middle: {rc}"));
    }
    let again = raw::call4(raw::MMAP, mid, 8 * P, READ_WRITE, 0);
    if again != mid as i64 {
        return Err(format!("mmap of the middle again at {mid:#x}: {again}"));
    }
    // SAFETY: the eight pages were just mapped read-write at `mid`.
    unsafe { core::ptr::write_volatile((mid + 7 * P) as *mut u64, 0x5a5a) };
    for (at, pages) in [(base, 4), (mid, 8), (base + 12 * P, 4)] {
        let rc = raw::call4(raw::MUMP, at, pages * P, 0, 0);
        if rc != 0 {
            return Err(format!("munmap of {pages} pages at {at:#x}: {rc}"));
        }
    }
    Ok("16 pages mapped, the middle 8 unmapped and mapped again in place, every piece unmapped".into())
}

/// The flags of MMAP at their edges: a bit the kernel does not know is refused, not
/// ignored; MAP_GUARDED is refused with an address the caller names; a guarded
/// range maps and unmaps whole, and part of it is refused.
fn mmap_flags() -> Result<String, String> {
    const P: u64 = 4096;
    const READ_WRITE: u64 = 0x3;
    const GUARDED: u64 = 0x100;
    for bit in [0x8u64, 0x80, 0x200, 1 << 31] {
        let rc = raw::call4(raw::MMAP, 0, P, READ_WRITE | bit, 0);
        if rc != raw::EINVAL {
            return Err(format!("unknown flag {bit:#x}: {rc}, not EINVAL"));
        }
    }
    let plain = raw::call4(raw::MMAP, 0, 4 * P, READ_WRITE, 0);
    if plain <= 0 {
        return Err(format!("plain mmap: {plain}"));
    }
    let plain = plain as u64;
    if raw::call4(raw::MUMP, plain, 4 * P, 0, 0) != 0 {
        return Err("munmap of the plain range".into());
    }
    let rc = raw::call4(raw::MMAP, plain, 4 * P, READ_WRITE | GUARDED, 0);
    if rc != raw::EINVAL {
        return Err(format!("guarded at a named address: {rc}, not EINVAL"));
    }
    let g = raw::call4(raw::MMAP, 0, 4 * P, READ_WRITE | GUARDED, 0);
    if g <= 0 {
        return Err(format!("guarded mmap: {g}"));
    }
    let g = g as u64;
    // SAFETY: the first and last pages of the four just mapped read-write.
    unsafe {
        core::ptr::write_volatile(g as *mut u64, 1);
        core::ptr::write_volatile((g + 3 * P) as *mut u64, 2);
    }
    let rc = raw::call4(raw::MUMP, g + P, P, 0, 0);
    if rc != raw::EINVAL {
        return Err(format!("munmap of part of a guarded range: {rc}, not EINVAL"));
    }
    let rc = raw::call4(raw::MUMP, g, 4 * P, 0, 0);
    if rc != 0 {
        return Err(format!("munmap of the guarded range: {rc}"));
    }
    Ok("unknown bits and a named address refused; a guarded range mapped, written, kept whole and unmapped".into())
}

/// No mapping may be writable and executable at once, whoever picks the
/// address; either alone is still given.
fn write_exec_refused() -> Result<String, String> {
    const P: u64 = 4096;
    const READ: u64 = 0x1;
    const WRITE: u64 = 0x2;
    const EXEC: u64 = 0x4;
    for flags in [WRITE | EXEC, READ | WRITE | EXEC, READ | WRITE | EXEC | 0x100] {
        let rc = raw::call4(raw::MMAP, 0, P, flags, 0);
        if rc != raw::EINVAL {
            return Err(format!("flags {flags:#x}: {rc}, not EINVAL"));
        }
    }
    let rw = raw::call4(raw::MMAP, 0, 2 * P, READ | WRITE, 0);
    if rw <= 0 {
        return Err(format!("read-write: {rw}"));
    }
    let rw = rw as u64;
    let rc = raw::call4(raw::MMAP, rw, 2 * P, READ | WRITE | EXEC, 0);
    if rc != raw::EINVAL {
        return Err(format!("write and execute at a named address: {rc}, not EINVAL"));
    }
    if raw::call4(raw::MUMP, rw, 2 * P, 0, 0) != 0 {
        return Err("munmap of the read-write range".into());
    }
    let rx = raw::call4(raw::MMAP, 0, P, READ | EXEC, 0);
    if rx <= 0 {
        return Err(format!("read-execute alone: {rx}"));
    }
    if raw::call4(raw::MUMP, rx as u64, P, 0, 0) != 0 {
        return Err("munmap of the read-execute page".into());
    }
    Ok("write with execute refused, at any address; read-write and read-execute each given".into())
}

/// rename(2) rules through std::fs::rename, and the modified time the store
/// stamps. A temporary renamed over a file replaces it in one step, which is
/// how cargo, rustc and git write a file atomically.
fn rename_and_mtime() -> Result<String, String> {
    use std::io::ErrorKind::{DirectoryNotEmpty, InvalidInput, IsADirectory, NotADirectory, NotFound, Unsupported};
    use std::time::{Duration, SystemTime};
    let root = "/tmp/spawn_proof/ren";
    let _ = std::fs::remove_dir_all(root);
    let at = |name: &str| format!("{root}/{name}");
    let refused = |old: &str, new: &str, want: std::io::ErrorKind| -> Result<(), String> {
        match std::fs::rename(at(old), at(new)) {
            Err(e) if e.kind() == want => Ok(()),
            other => Err(format!("rename {old} -> {new}: {other:?}, not {want:?}")),
        }
    };
    std::fs::create_dir_all(at("d1")).map_err(|e| format!("mkdir: {e:?}"))?;
    std::fs::write(at("x"), b"old").map_err(|e| format!("write x: {e:?}"))?;
    std::fs::write(at("x.tmp"), b"new").map_err(|e| format!("write x.tmp: {e:?}"))?;
    std::fs::rename(at("x.tmp"), at("x")).map_err(|e| format!("rename over x: {e:?}"))?;
    if std::fs::read(at("x")).map_err(|e| format!("read x: {e:?}"))? != b"new" {
        return Err("x does not hold what was renamed over it".into());
    }
    if std::fs::metadata(at("x.tmp")).is_ok() {
        return Err("x.tmp is still there".into());
    }
    std::fs::write(at("d1/f"), b"f").map_err(|e| format!("write d1/f: {e:?}"))?;
    std::fs::rename(at("d1"), at("d2")).map_err(|e| format!("rename d1 -> d2: {e:?}"))?;
    if std::fs::read(at("d2/f")).ok().as_deref() != Some(&b"f"[..]) || std::fs::metadata(at("d1")).is_ok() {
        return Err("d2/f missing or d1 left behind".into());
    }
    std::fs::create_dir_all(at("d3")).map_err(|e| format!("mkdir d3: {e:?}"))?;
    std::fs::write(at("d3/g"), b"g").map_err(|e| format!("write d3/g: {e:?}"))?;
    refused("d2", "d2/inner", InvalidInput)?;
    refused("d2", "d3", DirectoryNotEmpty)?;
    refused("x", "d3", IsADirectory)?;
    refused("d2", "x", NotADirectory)?;
    refused("x", "x/below", NotADirectory)?;
    refused("missing", "y", NotFound)?;
    std::fs::rename(at("x"), at("x")).map_err(|e| format!("rename x onto itself: {e:?}"))?;

    let meta = std::fs::metadata(at("x")).map_err(|e| format!("metadata: {e:?}"))?;
    let first = meta.modified().map_err(|e| format!("modified: {e:?}"))?;
    let now = SystemTime::now();
    let age = now.duration_since(first).unwrap_or(Duration::ZERO);
    if first > now + Duration::from_secs(1) || age > Duration::from_secs(60) {
        return Err(format!("modified {first:?} is not near now {now:?}"));
    }
    std::thread::sleep(Duration::from_millis(20));
    std::fs::write(at("x"), b"again").map_err(|e| format!("rewrite x: {e:?}"))?;
    let second = std::fs::metadata(at("x")).and_then(|m| m.modified()).map_err(|e| format!("modified again: {e:?}"))?;
    if second <= first {
        return Err(format!("a write did not move modified: {first:?} then {second:?}"));
    }
    if meta.accessed().map_err(|e| e.kind()) != Err(Unsupported) || meta.created().map_err(|e| e.kind()) != Err(Unsupported) {
        return Err("accessed or created answered without a store time behind it".into());
    }
    std::fs::remove_dir_all(root).map_err(|e| format!("cleanup: {e:?}"))?;
    let step = second.duration_since(first).unwrap_or_default();
    Ok(format!("a temporary replaced its file; a tree moved; six refusals as rename(2) gives them; modified near now and moved {}ms by a write", step.as_millis()))
}

/// File::create_new against itself: on a name that exists it is
/// AlreadyExists, and of eight threads racing to create one name, exactly
/// one succeeds, every round. A create that checked first and created after
/// could let two through.
fn create_new_exclusive() -> Result<String, String> {
    use std::io::ErrorKind::AlreadyExists;
    use std::sync::{Arc, Barrier};
    let dir = "/tmp/spawn_proof/excl";
    let _ = std::fs::remove_dir_all(dir);
    std::fs::create_dir_all(dir).map_err(|e| format!("mkdir: {e:?}"))?;
    let taken = format!("{dir}/taken");
    std::fs::write(&taken, b"x").map_err(|e| format!("write: {e:?}"))?;
    match std::fs::File::create_new(&taken) {
        Err(e) if e.kind() == AlreadyExists => {}
        other => return Err(format!("create_new on an existing file: {other:?}")),
    }
    const ROUNDS: usize = 40;
    const THREADS: usize = 8;
    for round in 0..ROUNDS {
        let name = Arc::new(format!("{dir}/race{round}"));
        let start = Arc::new(Barrier::new(THREADS));
        let racers: Vec<_> = (0..THREADS)
            .map(|_| {
                let (name, start) = (Arc::clone(&name), Arc::clone(&start));
                std::thread::spawn(move || {
                    start.wait();
                    match std::fs::File::create_new(name.as_str()) {
                        Ok(_) => Ok(true),
                        Err(e) if e.kind() == AlreadyExists => Ok(false),
                        Err(e) => Err(format!("{e:?}")),
                    }
                })
            })
            .collect();
        let mut won = 0;
        for r in racers {
            if r.join().map_err(|_| "racer panicked".to_string())?? {
                won += 1;
            }
        }
        if won != 1 {
            return Err(format!("round {round}: {won} of {THREADS} create_new calls succeeded"));
        }
    }
    std::fs::remove_dir_all(dir).map_err(|e| format!("cleanup: {e:?}"))?;
    Ok(format!("AlreadyExists on a taken name; one winner of {THREADS} in each of {ROUNDS} races"))
}

/// Permissions go to the store and come back; file times and locks, which the
/// store does not have, answer Unsupported rather than a silent success.
fn file_meta() -> Result<String, String> {
    use std::io::ErrorKind::Unsupported;
    let path = "/tmp/spawn_proof/meta";
    std::fs::write(path, b"x").map_err(|e| format!("write: {e:?}"))?;
    let readonly = |on: bool| -> Result<bool, String> {
        let mut p = std::fs::metadata(path).map_err(|e| format!("metadata: {e:?}"))?.permissions();
        p.set_readonly(on);
        std::fs::set_permissions(path, p).map_err(|e| format!("set_permissions({on}): {e:?}"))?;
        Ok(std::fs::metadata(path).map_err(|e| format!("metadata: {e:?}"))?.permissions().readonly())
    };
    if !readonly(true)? {
        return Err("read-only did not stick".into());
    }
    if readonly(false)? {
        return Err("writable did not stick".into());
    }
    let f = std::fs::File::options().read(true).write(true).open(path).map_err(|e| format!("open: {e:?}"))?;
    match f.set_modified(std::time::SystemTime::UNIX_EPOCH) {
        Err(e) if e.kind() == Unsupported => {}
        other => return Err(format!("set_modified gave {other:?}, not Unsupported")),
    }
    match f.lock() {
        Err(e) if e.kind() == Unsupported => {}
        other => return Err(format!("lock gave {other:?}, not Unsupported")),
    }
    match f.try_lock() {
        Err(std::fs::TryLockError::Error(e)) if e.kind() == Unsupported => {}
        other => return Err(format!("try_lock gave {other:?}, not Unsupported")),
    }
    drop(f);
    let _ = std::fs::remove_file(path);
    Ok("read-only set and cleared through the store; times and locks Unsupported".into())
}

/// A UDP receive honours its timeout and nonblocking mode, and each option
/// either does what the stack does or says Unsupported.
fn udp_options() -> Result<String, String> {
    use std::io::ErrorKind::{TimedOut, Unsupported, WouldBlock};
    let sock = std::net::UdpSocket::bind("0.0.0.0:4600").map_err(|e| format!("bind: {e:?}"))?;
    let mut buf = [0u8; 64];
    sock.set_read_timeout(Some(std::time::Duration::from_millis(300))).map_err(|e| format!("{e:?}"))?;
    let began = std::time::Instant::now();
    match sock.recv(&mut buf) {
        Err(e) if e.kind() == TimedOut || e.kind() == WouldBlock => {}
        other => return Err(format!("recv with a timeout and nothing sent gave {other:?}")),
    }
    let waited = began.elapsed();
    if waited < std::time::Duration::from_millis(250) {
        return Err(format!("the 300 ms timeout lapsed after {waited:?}"));
    }
    sock.set_nonblocking(true).map_err(|e| format!("{e:?}"))?;
    match sock.recv(&mut buf) {
        Err(e) if e.kind() == WouldBlock => {}
        other => return Err(format!("a nonblocking recv gave {other:?}, not WouldBlock")),
    }
    sock.set_ttl(64).map_err(|e| format!("set_ttl(64): {e:?}"))?;
    for (what, r) in [
        ("set_ttl(32)", sock.set_ttl(32)),
        ("set_broadcast(true)", sock.set_broadcast(true)),
        ("set_multicast_ttl_v4", sock.set_multicast_ttl_v4(4)),
    ] {
        match r {
            Err(e) if e.kind() == Unsupported => {}
            other => return Err(format!("{what} gave {other:?}, not Unsupported")),
        }
    }
    Ok(format!("timeout waited {waited:?}; nonblocking WouldBlock; ttl 64 kept, others Unsupported"))
}

/// A peer on the host (the 10.0.2.2, port 4590 of QEMU) sends 256 KiB, byte i
/// being (i * 31 + 7) mod 256. Every byte must arrive, read through buffers of
/// odd sizes, half of them in nonblocking mode, where a read that lapses used
/// to lose what the service had already taken. With no peer it says SKIP.
fn tcp_stream_intact() {
    use std::io::Read;
    const TOTAL: usize = 256 * 1024;
    let peer: std::net::SocketAddr = "10.0.2.2:4590".parse().expect("address");
    let mut s = match std::net::TcpStream::connect_timeout(&peer, std::time::Duration::from_secs(5)) {
        Ok(s) => s,
        Err(e) => {
            println!("NONOS spawn proof SKIP tcp stream intact: {}", super::local_peer::why(peer, &e));
            return;
        }
    };
    let result = (|| -> Result<String, String> {
        match s.set_nodelay(false) {
            Err(e) if e.kind() == std::io::ErrorKind::Unsupported => {}
            other => return Err(format!("set_nodelay(false) gave {other:?}, not Unsupported")),
        }
        let sizes = [1usize, 3, 17, 512, 1536, 4096, 40000];
        let mut got = Vec::with_capacity(TOTAL);
        let mut turn = 0usize;
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
        while got.len() < TOTAL {
            if std::time::Instant::now() > deadline {
                return Err(format!("only {} of {TOTAL} bytes in 120 s", got.len()));
            }
            let nonblocking = turn % 2 == 1;
            s.set_nonblocking(nonblocking).map_err(|e| format!("{e:?}"))?;
            let mut buf = vec![0u8; sizes[turn % sizes.len()]];
            turn += 1;
            match s.read(&mut buf) {
                Ok(0) => return Err(format!("the stream ended after {} bytes", got.len())),
                Ok(n) => got.extend_from_slice(&buf[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(std::time::Duration::from_millis(2))
                }
                Err(e) => return Err(format!("read after {} bytes: {e:?}", got.len())),
            }
        }
        if let Some(i) = (0..TOTAL).find(|&i| got[i] != ((i * 31 + 7) % 256) as u8) {
            return Err(format!("byte {i} differs: a read lost or reordered data"));
        }
        Ok(format!("{TOTAL} bytes intact over {turn} reads, half nonblocking"))
    })();
    report("tcp stream intact", result);
}

/// Datagrams to the UDP echo of the host (QEMU 10.0.2.2:4591) and back. The
/// payload must come back as sent, without the six bytes of source address
/// the UDP service puts ahead of it, and recv_from must name the echo as its
/// sender. A datagram longer than the buffer is cut, and none of it is left
/// for the next read. A connected socket sends and receives without
/// addresses; an unconnected one refuses send.
fn udp_datagrams() -> Result<String, String> {
    use std::io::ErrorKind::{NotConnected, TimedOut, WouldBlock};
    use std::net::{SocketAddr, UdpSocket};
    let echo: SocketAddr = "10.0.2.2:4591".parse().expect("address");
    let s = UdpSocket::bind("0.0.0.0:0").map_err(|e| format!("bind: {e:?}"))?;
    s.set_read_timeout(Some(std::time::Duration::from_secs(5))).map_err(|e| format!("{e:?}"))?;
    match s.send(b"nowhere") {
        Err(e) if e.kind() == NotConnected => {}
        other => return Err(format!("send unconnected: {other:?}, not NotConnected")),
    }
    s.send_to(b"hello-nonos", echo).map_err(|e| format!("send_to: {e:?}"))?;
    let mut buf = [0u8; 64];
    let (n, from) = s.recv_from(&mut buf).map_err(|e| format!("recv_from: {e:?}"))?;
    if &buf[..n] != b"hello-nonos" {
        return Err(format!("echo came back as {:?}", &buf[..n]));
    }
    if from != echo {
        return Err(format!("recv_from named {from}, not {echo}"));
    }
    let long: Vec<u8> = (0..100u8).collect();
    s.send_to(&long, echo).map_err(|e| format!("send_to 100: {e:?}"))?;
    let mut small = [0u8; 10];
    let (n, _) = s.recv_from(&mut small).map_err(|e| format!("recv_from 10: {e:?}"))?;
    if n != 10 || small[..] != long[..10] {
        return Err(format!("a 100-byte datagram into 10 bytes gave {n}: {small:?}"));
    }
    s.set_read_timeout(Some(std::time::Duration::from_millis(500))).map_err(|e| format!("{e:?}"))?;
    match s.recv_from(&mut buf) {
        Err(e) if e.kind() == TimedOut || e.kind() == WouldBlock => {}
        other => return Err(format!("the cut datagram's rest came back: {other:?}")),
    }
    s.set_read_timeout(Some(std::time::Duration::from_secs(5))).map_err(|e| format!("{e:?}"))?;
    s.connect(echo).map_err(|e| format!("connect: {e:?}"))?;
    s.send(b"connected").map_err(|e| format!("send connected: {e:?}"))?;
    let n = s.recv(&mut buf).map_err(|e| format!("recv connected: {e:?}"))?;
    if &buf[..n] != b"connected" {
        return Err(format!("connected echo came back as {:?}", &buf[..n]));
    }
    Ok(format!("payload whole and from {echo}; 100 bytes cut to 10 with nothing left over; connected send and recv; unconnected send refused"))
}

/// The UDP of the host echo through socket2, as tokio and other crates reach
/// sockets. The socket says it is DGRAM; recv_from returns the payload as
/// sent, without the service six-byte sender, and names the echo; and a
/// read timeout set on the socket holds, where it used to be set on a
/// borrowed std socket and lost, so the read waited forever.
fn socket2_datagrams() -> Result<String, String> {
    use socket2::{Domain, Protocol, SockAddr, Socket, Type};
    use std::mem::MaybeUninit;
    use std::time::{Duration, Instant};
    let echo: std::net::SocketAddr = "10.0.2.2:4591".parse().expect("address");
    let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP)).map_err(|e| format!("new: {e:?}"))?;
    if s.r#type().map_err(|e| format!("{e:?}"))? != Type::DGRAM {
        return Err("type() is not DGRAM".into());
    }
    let any: std::net::SocketAddr = "0.0.0.0:0".parse().expect("address");
    s.bind(&SockAddr::from(any)).map_err(|e| format!("bind: {e:?}"))?;
    s.set_read_timeout(Some(Duration::from_secs(5))).map_err(|e| format!("{e:?}"))?;
    s.send_to(b"socket2-nonos", &SockAddr::from(echo)).map_err(|e| format!("send_to: {e:?}"))?;
    let mut buf = [MaybeUninit::<u8>::uninit(); 64];
    let (n, from) = s.recv_from(&mut buf).map_err(|e| format!("recv_from: {e:?}"))?;
    // SAFETY: recv_from wrote the first n bytes.
    let got: Vec<u8> = buf[..n].iter().map(|b| unsafe { b.assume_init() }).collect();
    if got != b"socket2-nonos" {
        return Err(format!("echo came back as {got:?}"));
    }
    if from.as_socket() != Some(echo) {
        return Err(format!("recv_from named {:?}, not {echo}", from.as_socket()));
    }
    s.set_read_timeout(Some(Duration::from_millis(300))).map_err(|e| format!("{e:?}"))?;
    if s.read_timeout().map_err(|e| format!("{e:?}"))? != Some(Duration::from_millis(300)) {
        return Err("read_timeout() is not what was set".into());
    }
    let start = Instant::now();
    match s.recv(&mut buf) {
        Err(e) if matches!(e.kind(), std::io::ErrorKind::TimedOut | std::io::ErrorKind::WouldBlock) => {}
        other => return Err(format!("a read with nothing sent gave {other:?}")),
    }
    let waited = start.elapsed();
    if waited > Duration::from_secs(5) {
        return Err(format!("the 300 ms timeout took {waited:?}"));
    }
    Ok(format!("DGRAM; payload whole from {echo}; an idle read timed out after {} ms", waited.as_millis()))
}

/// A stream opened on this thread, half read on a worker that then ends, the
/// rest read here after the reaper of the socket service has had its turn. Each
/// thread is a pid of its own on NONOS, so this shows net.sockets takes a
/// socket from any thread of the process that made it, and keeps it until
/// the process, not the thread, ends. The host peer serves one connection at
/// a time, so this one waits out those of the last check.
fn tcp_across_threads() {
    use std::io::Read;
    const TOTAL: usize = 256 * 1024;
    const HALF: usize = TOTAL / 2;
    let peer: std::net::SocketAddr = "10.0.2.2:4590".parse().expect("address");
    let s = match std::net::TcpStream::connect_timeout(&peer, std::time::Duration::from_secs(5)) {
        Ok(s) => s,
        Err(e) => {
            println!("NONOS spawn proof SKIP tcp stream across threads: {}", super::local_peer::why(peer, &e));
            return;
        }
    };
    let result = (|| -> Result<String, String> {
        let worker = std::thread::spawn(move || -> Result<(std::net::TcpStream, Vec<u8>), String> {
            let mut s = s;
            let mut first = vec![0u8; HALF];
            s.read_exact(&mut first).map_err(|e| format!("read on the worker: {e:?}"))?;
            Ok((s, first))
        });
        let (mut s, mut got) = worker.join().map_err(|_| "worker panicked".to_string())??;
        std::thread::sleep(std::time::Duration::from_millis(2500));
        s.set_read_timeout(Some(std::time::Duration::from_secs(60))).map_err(|e| format!("{e:?}"))?;
        let mut rest = vec![0u8; TOTAL - HALF];
        s.read_exact(&mut rest).map_err(|e| format!("read here after the worker ended: {e:?}"))?;
        got.extend_from_slice(&rest);
        if let Some(i) = (0..TOTAL).find(|&i| got[i] != ((i * 31 + 7) % 256) as u8) {
            return Err(format!("byte {i} differs"));
        }
        match s.read(&mut [0u8; 16]) {
            Ok(0) => {}
            other => return Err(format!("after every byte, {other:?}, not the end of the stream")),
        }
        Ok(format!("{HALF} bytes read on a worker that then ended, {} here after a reap, then end of stream", TOTAL - HALF))
    })();
    report("tcp stream across threads", result);
}

/// The upstream std test suite, when the store carries it (a development
/// image does): the output of libtest reaches serial through this process
/// stdout, which an inherited child stream is copied to.
fn std_tests() {
    if std::fs::metadata("/capsules/std_tests.elf").is_err() {
        return;
    }
    println!("NONOS std tests START");
    match Command::new("std_tests").arg("--test-threads=1").status() {
        Ok(status) => println!("NONOS std tests DONE: {status}"),
        Err(e) => println!("NONOS std tests DONE: not started: {e}"),
    }
}

/// argv (an empty argument kept), cwd, a new and an inherited variable,
/// piped stdin with end of input, piped stdout, and the exit code.
fn roundtrip() -> Result<String, String> {
    let mut child = Command::new(SELF)
        .args(["child", "a b", ""])
        .env("NONOS_PROOF", "42")
        .current_dir("/tmp/spawn_proof")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn: {e}"))?;
    let pid = child.id();
    let mut stdin = child.stdin.take().ok_or("no stdin pipe")?;
    stdin.write_all(b"hello nonos\n").map_err(|e| format!("stdin write: {e}"))?;
    drop(stdin);
    let out = child.wait_with_output().map_err(|e| format!("wait: {e}"))?;
    let text = String::from_utf8_lossy(&out.stdout);
    let want = [
        r#"child argv=["a b", ""]"#,
        "child cwd=/tmp/spawn_proof",
        "child env NONOS_PROOF=42",
        "child env INHERITED=from-parent",
        "child stdin=HELLO NONOS",
        "child mspn=-1",
        "child mcld=-1",
    ];
    for line in want {
        if !text.lines().any(|l| l == line) {
            return Err(format!("missing {line:?} in {text:?}"));
        }
    }
    if out.status.code() != Some(crate::child::EXIT) {
        return Err(format!("exit {:?}, expected {}", out.status.code(), crate::child::EXIT));
    }
    Ok(format!("pid {pid}: argv, cwd, env, stdin to EOF, stdout, exit 7; child refused MSPN and MCLD"))
}

/// The manifest declares two endpoint pairs: this process holds one, a
/// running child the other, so a third copy must be refused as busy.
fn busy() -> Result<String, String> {
    let held = || Command::new(SELF).arg("child").stdin(Stdio::piped()).stdout(Stdio::null()).spawn();
    let mut first = held().map_err(|e| format!("first spawn: {e}"))?;
    let mut second = held().map_err(|e| format!("second spawn: {e}"))?;
    let third = Command::new(SELF).arg("child").spawn();
    drop(first.stdin.take());
    drop(second.stdin.take());
    let status = first.wait().map_err(|e| format!("wait: {e}"))?;
    let _ = second.wait();
    match third {
        Err(e) if e.kind() == std::io::ErrorKind::ResourceBusy => {
            Ok(format!("fourth copy refused ({e}); first exited {status}"))
        }
        Err(e) => Err(format!("fourth copy refused with {e:?}, expected busy")),
        Ok(mut c) => {
            let _ = c.kill();
            Err("a fourth copy started with every endpoint pair live".into())
        }
    }
}

/// A grandchild reads the stdin of its parent. This side starts a middle copy
/// (raw MkProcSpawn, to grant it ProcessSpawn, which the manifest offers but
/// the Command of std never asks for), feeds its stdin two lines and closes it.
/// The middle starts the echo copy with the defaults of the std, inheriting stdin and
/// stdout. The two lines must come back from the stdout of the middle, and the
/// middle must exit 0, the status of the echo.
fn inherited_stdin() -> Result<String, String> {
    const SENT: &[u8] = b"first line\nsecond line\n";
    let files = Files::read(BASE).map_err(|e| format!("read: {e}"))?;
    let start = [&b"\x01nonos-start/1"[..], b"cwd=/tmp/spawn_proof", b"\x01", b"spawn_proof", b"stdin-middle"].join(&0u8);
    let pid = files.spawn(raw::PROCESS_SPAWN, &start);
    if pid <= 0 {
        return Err(format!("spawn of the middle: {pid}"));
    }
    let pid = pid as u64;
    let fed = raw::call4(raw::MPIN, pid, SENT.as_ptr() as u64, SENT.len() as u64, 0);
    let closed = raw::call4(raw::MPIN, pid, SENT.as_ptr() as u64, 0, 0);
    if fed != SENT.len() as i64 || closed != 0 {
        return Err(format!("feeding the middle: {fed}, closing: {closed}"));
    }
    let mut got = Vec::new();
    let mut buf = [0u8; 4096];
    let drain = |got: &mut Vec<u8>, buf: &mut [u8; 4096]| loop {
        let n = raw::call4(raw::MOUT, pid, buf.as_mut_ptr() as u64, buf.len() as u64, 0);
        if n <= 0 {
            break;
        }
        got.extend_from_slice(&buf[..n as usize]);
    };
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let code = loop {
        drain(&mut got, &mut buf);
        let rc = raw::call4(raw::MWAT, pid, 50, 0, 0);
        if rc != raw::ETIMEDOUT {
            break rc;
        }
        if std::time::Instant::now() > deadline {
            return Err(format!("the middle had not exited after 60 s; read {:?}", String::from_utf8_lossy(&got)));
        }
    };
    drain(&mut got, &mut buf);
    match (code, got.as_slice() == SENT) {
        (0, true) => Ok("two lines fed to a child reached its own child through an inherited stdin, and came back through the inherited stdout".into()),
        _ => Err(format!("middle exited {code}, printed {:?}", String::from_utf8_lossy(&got))),
    }
}

/// Crypto is in the optional set of the manifest but not in those of the parent.
fn beyond_parent() -> Result<String, String> {
    let files = Files::read(BASE).map_err(|e| format!("read: {e}"))?;
    let rc = files.spawn(CRYPTO, b"spawn_proof\0child");
    if rc == raw::EPERM {
        Ok("asking Crypto for the child: EPERM".into())
    } else {
        Err(format!("asking Crypto for the child returned {rc}"))
    }
}

/// One byte of the image flipped: the payload no longer measures to the
/// signed hash.
fn tampered() -> Result<String, String> {
    let mut files = Files::read(BASE).map_err(|e| format!("read: {e}"))?;
    let at = files.elf.len() / 2;
    files.elf[at] ^= 0x01;
    let rc = files.spawn(0, b"spawn_proof\0child");
    if rc == raw::EACCES {
        Ok(format!("byte {at} flipped: EACCES"))
    } else {
        Err(format!("tampered image returned {rc}"))
    }
}
