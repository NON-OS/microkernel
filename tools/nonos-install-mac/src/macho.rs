// NONOS Operating System (AGPL-3.0-or-later)
//! The first stage as the boot object iBoot enters on M4-class and later
//! SoCs, where a --raw object is refused with "the version of macOS on the
//! selected disk needs to be reinstalled" (seen on the M5, 10 Dec 2026):
//! an MH_FILESET Mach-O whose one member, com.apple.kernel, holds the raw
//! stage at the start of __TEXT_EXEC, entered 0x800 in by LC_UNIXTHREAD
//! with x16 the image base. __TEXT_EXEC is padded with zeros to a 16 MiB
//! slot, 2 MiB of alignment less a page and a 176 MiB window, since kmutil
//! derives the executable range (kcrz) from file offsets. Written from the
//! layout aurora-silicon/aura documents (docs/macho-boot-object.md); no
//! code is shared. Enrolled with `kmutil configure-boot --compress`.

#[path = "../../nonos-apple-boot-object/src/exec_window.rs"]
mod exec_window;
#[path = "macho_info.rs"]
mod info;

pub use exec_window::EXEC_WINDOW as WINDOW;
use info::{plist, Cmds};
use sha2::{Digest, Sha256};

const PAGE: u64 = 0x4000;
const VA: u64 = 0xFFFF_FE00_0700_4000;
/// The outer header page, then the member header page, then the stage.
pub const EXEC_OFF: u64 = 0x10000;
const ARM64: u32 = 0x0100_000C;
const ARM64E_KERNEL: u32 = 0xC000_0002;
const R: u32 = 1;
const W: u32 = 2;
const X: u32 = 4;
/// The stage enters here, the entry of the raw image itself (link.ld).
pub const ENTRY: u64 = 0x800;

/// Offsets of the parts after a window: the plist, then __DATA, __LINKEDIT.
pub const fn info_off(window: u64) -> u64 {
    EXEC_OFF + window
}
pub const fn link_off(window: u64) -> u64 {
    info_off(window) + 2 * PAGE
}

/// Whether a Mac whose `machdep.cpu.brand_string` is `brand` (as "Apple M5")
/// is M4-class or later, where iBoot refuses a --raw object.
pub fn needed(brand: &str) -> bool {
    generation(brand).is_some_and(|m| m >= 4)
}

/// The n of "Apple Mn", or None where `brand` names no such chip.
pub fn generation(brand: &str) -> Option<u32> {
    let n = brand.trim().strip_prefix("Apple M")?;
    let digits: String = n.chars().take_while(char::is_ascii_digit).collect();
    digits.parse().ok()
}

/// The Mach-O around `raw`, or None when the stage has no entry at 0x800
/// or does not fit the window.
pub fn wrap(raw: &[u8]) -> Option<Vec<u8>> {
    wrap_in(raw, WINDOW)
}

/// `wrap` with a window of another size, as the tests hold it to an object
/// kmutil accepted.
pub fn wrap_in(raw: &[u8], window: u64) -> Option<Vec<u8>> {
    if (raw.len() as u64) < ENTRY + 4 || raw.len() as u64 > window {
        return None;
    }
    let (info_off, link_off) = (info_off(window), link_off(window));
    let mut uid = [0u8; 16];
    uid.copy_from_slice(&Sha256::digest(raw)[..16]);
    let exec = VA + EXEC_OFF;
    let info = plist(&uid);
    let mut c = Cmds::default();
    let uuid = |c: &mut Cmds| c.cmd(0x1B, &uid);
    let build = |c: &mut Cmds| c.cmd(0x32, &[0; 16]);
    let thread = |c: &mut Cmds| c.thread(exec + ENTRY, exec);
    uuid(&mut c);
    build(&mut c);
    thread(&mut c);
    c.cmd(0x8000_0034, &[(link_off as u32).to_le_bytes(), 56u32.to_le_bytes()].concat());
    c.seg(b"__TEXT", VA, 0x8000, 0, R, &[]);
    c.seg(b"__PRELINK_TEXT", VA + 0x8000, 0x8000, 0x8000, R, &[(b"__text", 0x8000_0400, 0x8000)]);
    c.seg(b"__TEXT_EXEC", exec, window, EXEC_OFF, R | X, &[]);
    c.seg(
        b"__PRELINK_INFO",
        VA + info_off,
        PAGE,
        info_off,
        R | W,
        &[(b"__info", 0, info.len() as u64)],
    );
    c.seg(b"__DATA", VA + info_off + PAGE, PAGE, info_off + PAGE, R | W, &[]);
    c.seg(b"__LINKEDIT", VA + link_off, PAGE, link_off, R, &[]);
    c.fileset(VA + 0x8000, 0x8000, b"com.apple.kernel");
    let mut m = Cmds::default();
    m.seg(b"__TEXT", VA + 0x8000, 0x8000, 0x8000, R, &[]);
    m.seg(b"__TEXT_EXEC", exec, window, EXEC_OFF, R | X, &[]);
    m.seg(b"__DATA", VA + info_off + PAGE, PAGE, info_off + PAGE, R | W, &[]);
    m.seg(b"__LINKEDIT", VA + link_off, PAGE, link_off, R, &[]);
    m.cmd(0x2, &[0; 16]);
    m.cmd(0xB, &[0; 72]);
    uuid(&mut m);
    build(&mut m);
    thread(&mut m);
    let mut out = vec![0u8; (link_off + PAGE) as usize];
    put(&mut out, 0, &c.header(12, 0, ARM64, ARM64E_KERNEL));
    put(&mut out, 0x8000, &m.header(2, 0x8020_0001, ARM64, ARM64E_KERNEL));
    put(&mut out, EXEC_OFF, raw);
    put(&mut out, info_off, &info);
    let fixups: [u32; 14] = [0, 28, 56, 56, 0, 1, 0, 6, 0, 0, 0, 0, 0, 0];
    put(&mut out, link_off, &fixups.iter().flat_map(|w| w.to_le_bytes()).collect::<Vec<_>>());
    Some(out)
}

fn put(out: &mut [u8], at: u64, bytes: &[u8]) {
    out[at as usize..at as usize + bytes.len()].copy_from_slice(bytes);
}
