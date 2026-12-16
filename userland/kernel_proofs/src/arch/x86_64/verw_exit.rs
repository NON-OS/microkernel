// NONOS Operating System (AGPL-3.0-or-later)

/*
 * Every return to user mode clears the MDS buffers of the CPU. The kernel
 * sources are walked for each iretq and sysretq, and the to-user exits are
 * counted against the VERWs that guard them: each iretq stub carries
 * VERW_TO_USER (asm) or verw_to_user! (naked Rust) directly before it, on
 * the branch that returns to CPL 3, and the exits of the syscall stub follow
 * kernel_exit in syscall_handler. A new iretq without one fails the count.
 */

use std::path::{Path, PathBuf};

/// The one iretq that never returns to user mode: the handler of the early IDT,
/// live only before the real IDT, with interrupts off and no user code yet.
const KERNEL_ONLY: &[&str] = &["src/sys/idt/setup.rs"];

/// Leaves only through sysretq or its iretq fallback, after kernel_exit.
const SYSCALL_STUB: &str = "src/arch/x86_64/asm/syscall.S";

fn kernel() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("read the kernel source tree") {
        let p = e.expect("a directory entry").path();
        if p.is_dir() {
            walk(&p, out);
        } else if matches!(p.extension().and_then(|x| x.to_str()), Some("rs" | "S" | "inc")) {
            out.push(p);
        }
    }
}

/// The instruction, not a mention of it: a line that is the mnemonic, as
/// assembler text or as one string of a naked stub.
fn is_exit(line: &str) -> bool {
    let t = line.trim();
    ["iretq", "sysretq", "\"iretq\",", "core::arch::naked_asm!(\"iretq\");"].contains(&t)
}

fn is_verw(line: &str) -> bool {
    let t = line.trim();
    t == "VERW_TO_USER" || t.ends_with("spectre_mitigations::verw_to_user!(),")
}

struct Exit {
    file: String,
    line: usize,
    guarded: bool,
}

fn exits() -> (Vec<Exit>, usize) {
    let root = kernel();
    let mut files = Vec::new();
    walk(&root.join("src/arch/x86_64"), &mut files);
    walk(&root.join("src/process"), &mut files);
    walk(&root.join("src/interrupts"), &mut files);
    walk(&root.join("src/sys"), &mut files);
    let (mut out, mut verws) = (Vec::new(), 0);
    for f in files {
        let rel = f.strip_prefix(&root).unwrap().to_string_lossy().into_owned();
        let text = std::fs::read_to_string(&f).expect("read a kernel source");
        let lines: Vec<&str> = text.lines().collect();
        verws += lines.iter().filter(|l| is_verw(l)).count();
        for (i, _l) in lines.iter().enumerate().filter(|(_, l)| is_exit(l)) {
            // Between the VERW and the exit only a label or dropping the
            // error code, neither of which touches memory.
            let back = lines[i.saturating_sub(3)..i].iter().rev();
            let guarded = back.take_while(|p| !is_exit(p)).any(|p| is_verw(p));
            out.push(Exit { file: rel.clone(), line: i + 1, guarded });
        }
    }
    (out, verws)
}

#[test]
fn every_to_user_iretq_has_its_verw_and_the_counts_match() {
    let (all, verws) = exits();
    let to_user: Vec<&Exit> = all
        .iter()
        .filter(|e| !KERNEL_ONLY.contains(&e.file.as_str()) && e.file != SYSCALL_STUB)
        .collect();
    for e in &to_user {
        assert!(e.guarded, "{}:{} returns to user mode with no VERW before it", e.file, e.line);
    }
    assert_eq!(to_user.len(), verws, "to-user iretq stubs and VERW sites differ in number");
    // interrupt_common, the three trampoline bodies, the four naked stubs.
    assert_eq!(to_user.len(), 8, "an iretq stub was added or removed: {}", to_user.len());
    let kernel_only = all.iter().filter(|e| KERNEL_ONLY.contains(&e.file.as_str())).count();
    assert_eq!(kernel_only, 1, "the early IDT handler is the one kernel-only iretq");
}

#[test]
fn the_syscall_exits_follow_kernel_exit() {
    let (all, _) = exits();
    let syscall = all.iter().filter(|e| e.file == SYSCALL_STUB).count();
    assert_eq!(syscall, 2, "sysretq and its non-canonical iretq fallback");
    let entry = std::fs::read_to_string(kernel().join("src/arch/x86_64/syscall/manager/entry.rs"))
        .expect("read the syscall handler");
    let body = &entry[entry.find("fn syscall_handler").expect("syscall_handler")..];
    let body = &body[..body.find("\n}\n").expect("its end")];
    let call = body.find("handle(number").expect("the call");
    let exit = body.find("kernel_exit();").expect("kernel_exit in syscall_handler");
    assert!(call < exit, "kernel_exit runs after the call, as the last step before the stub");
    assert!(!body[exit..].contains("return"), "no path leaves before kernel_exit");
}

#[test]
fn the_flag_is_set_from_cpuid_and_both_forms_read_it() {
    let read = |p: &str| std::fs::read_to_string(kernel().join(p)).expect(p);
    let mds = read("src/security/hardening/spectre_mitigations/mds.rs");
    let inc = read("src/arch/x86_64/asm/verw.inc");
    let enable = read("src/security/hardening/spectre_mitigations/enable.rs");
    for text in [mds, inc].map(|t| t.split_whitespace().collect::<Vec<_>>().join(" ")) {
        assert!(text.contains("cmp byte ptr [rip + NONOS_MD_CLEAR], 0"), "the gate");
        assert!(text.contains("verw word ptr [rip + NONOS_VERW_SEL]"), "the clear");
    }
    assert!(enable.contains("super::mds::set_md_clear(status.mds_clear_enabled);"));
    assert!(enable.contains("status.mds_clear_enabled = cpuid::has_md_clear();"));
}
