// NONOS Operating System (AGPL-3.0-or-later)
//! W^X for a user page on each architecture the kernel builds for, read from
//! the bits the hardware reads: the entry `leaf` of x86_64, aarch64 and
//! riscv64 (src/arch/paging/descriptor) makes from any flag word is
//! writable and executable at user level only when the word asked for both,
//! and the paging manager refuses a word that asks for both before it
//! installs one (kernel_proofs, wx_install_pins.rs). A word that leaves out
//! WRITABLE gives no writable entry, one that sets NO_EXECUTE no executable
//! one, on every backend. On aarch64 and riscv64 a user page is never one
//! the kernel may execute, by PXN and by the rule of the privileged spec
//! that supervisor mode fetches no instruction from a U page.

use crate::descriptor::{aarch64, flags, riscv64, x86_64};

const FLAGS: [u64; 11] = [
    flags::PRESENT,
    flags::WRITABLE,
    flags::USER,
    flags::WRITE_THROUGH,
    flags::NO_CACHE,
    flags::ACCESSED,
    flags::DIRTY,
    flags::HUGE,
    flags::GLOBAL,
    flags::DEVICE,
    flags::NO_EXECUTE,
];

const PA: u64 = 0x0000_0001_2345_6000;

fn request(combo: u32) -> u64 {
    FLAGS.iter().enumerate().filter(|(bit, _)| combo >> bit & 1 != 0).map(|(_, f)| *f).sum()
}

/// What the hardware reads from an entry at user level: present, writable,
/// executable.
struct User {
    present: bool,
    write: bool,
    exec: bool,
}

/// x86_64: P, R/W and U/S on the leaf, XD clear (SDM vol. 3, 4.6).
fn x86(e: u64) -> User {
    let user = e & 1 << 2 != 0;
    User { present: e & 1 != 0 && user, write: e & 1 << 1 != 0, exec: e & 1 << 63 == 0 }
}

/// aarch64: valid, AP[1] for EL0, AP[2] clear for write, UXN clear.
fn arm(e: u64) -> User {
    let user = e & 1 << 6 != 0;
    User { present: e & 1 != 0 && user, write: e & 1 << 7 == 0, exec: e & 1 << 54 == 0 }
}

/// riscv64: V, U, W and X of an Sv39/Sv48 leaf.
fn rv(e: u64) -> User {
    let user = e & 1 << 4 != 0;
    User { present: e & 1 != 0 && user, write: e & 1 << 2 != 0, exec: e & 1 << 3 != 0 }
}

type Backend = (&'static str, fn(u64, u64) -> u64, fn(u64) -> User);

fn backends() -> [Backend; 3] {
    [("x86_64", x86_64::leaf, x86), ("aarch64", aarch64::leaf, arm), ("riscv64", riscv64::leaf, rv)]
}

#[test]
fn a_user_page_is_writable_and_executable_only_when_both_were_asked() {
    for (arch, leaf, read) in backends() {
        for combo in 0..1u32 << FLAGS.len() {
            let f = request(combo);
            let u = read(leaf(PA, f));
            if !u.present {
                continue;
            }
            let asked_w = f & flags::WRITABLE != 0;
            let asked_x = f & flags::NO_EXECUTE == 0;
            assert_eq!(u.write, asked_w, "{arch} {f:#x}: write");
            assert_eq!(u.exec, asked_x, "{arch} {f:#x}: execute");
            assert_eq!(u.write && u.exec, asked_w && asked_x, "{arch} {f:#x}: W and X");
        }
    }
}

#[test]
fn every_backend_maps_a_user_page_when_it_is_asked_to() {
    for (arch, leaf, read) in backends() {
        for extra in [0, flags::WRITABLE, flags::NO_EXECUTE, flags::WRITABLE | flags::NO_EXECUTE] {
            let f = flags::PRESENT | flags::USER | extra;
            assert!(read(leaf(PA, f)).present, "{arch} {f:#x}");
        }
        assert!(!read(leaf(PA, flags::PRESENT)).present, "{arch}: a kernel page is no user page");
    }
}

#[test]
fn the_kernel_executes_no_user_page_on_arm() {
    const PXN: u64 = 1 << 53;
    for combo in 0..1u32 << FLAGS.len() {
        let f = request(combo) | flags::USER;
        assert_ne!(aarch64::leaf(PA, f) & PXN, 0, "{f:#x}");
    }
}

#[test]
fn a_user_page_on_riscv_is_one_supervisor_mode_does_not_fetch_from() {
    for combo in 0..1u32 << FLAGS.len() {
        let f = request(combo) | flags::USER | flags::PRESENT;
        let e = riscv64::leaf(PA, f);
        assert_ne!(e & 1 << 4, 0, "{f:#x}: U set");
        assert!(riscv64::is_user(e) && riscv64::is_block(e), "{f:#x}: a user leaf");
    }
}

#[test]
fn the_read_backs_agree_with_the_bits_on_every_backend() {
    for combo in 0..1u32 << FLAGS.len() {
        let f = request(combo) | flags::USER;
        let (x, a, r) = (x86_64::leaf(PA, f), aarch64::leaf(PA, f), riscv64::leaf(PA, f));
        if f & flags::PRESENT != 0 {
            assert_eq!(x86_64::is_writable(x), x86(x).write, "x86_64 {f:#x}");
            assert_eq!(x86_64::is_executable(x), x86(x).exec, "x86_64 {f:#x}");
            assert_eq!(aarch64::is_writable(a), arm(a).write, "aarch64 {f:#x}");
            assert_eq!(aarch64::read::is_executable(a), arm(a).exec, "aarch64 {f:#x}");
            assert_eq!(riscv64::is_writable(r), rv(r).write, "riscv64 {f:#x}");
            assert_eq!(riscv64::is_executable(r), rv(r).exec, "riscv64 {f:#x}");
        }
    }
}
