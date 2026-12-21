// NONOS Operating System (AGPL-3.0-or-later)
//! The thread trampoline reads what the spawner writes, and the layer's
//! install copies and declares both files that hold its registers.

use crate::std_trap_tests::{read, OWNERS, STD};

#[test]
fn the_trampoline_reads_what_the_spawner_writes() {
    let regs = read(OWNERS[1]);
    for arm in [
        "\"mov rdi, [rsp + 8]\", \"call qword ptr [rsp]\"",
        "\"ldr x0, [sp, #8]\", \"ldr x16, [sp]\", \"blr x16\"",
        "\"ld a0, 8(sp)\", \"ld t0, 0(sp)\", \"jalr t0\"",
    ] {
        assert!(regs.contains(arm), "trampoline: {arm}");
    }
    let spawn = read("sys/thread/nonos.rs");
    assert!(spawn.contains("let entry_sp = top.wrapping_sub(16).cast::<u64>();"));
    assert!(spawn.contains("entry_sp.write(start as usize as u64);"));
    assert!(spawn.contains("top.wrapping_sub(8).cast::<u64>().write((data as usize) as u64);"));
    assert!(spawn.contains("thread_spawn(entry, entry_sp.addr() as u64)"));
}

#[test]
fn the_layer_installs_every_pal_file() {
    let apply = read("apply.sh");
    let pal = read("sys/pal/nonos/mod.rs");
    let dir = std::fs::read_dir(format!("{STD}/sys/pal/nonos")).unwrap();
    let mut names: Vec<String> =
        dir.map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    assert!(OWNERS.iter().all(|o| names.iter().any(|n| o.ends_with(n.as_str()))));
    let copied = installed(&apply);
    for name in names {
        assert!(copied.contains(&name), "apply.sh does not install sys/pal/nonos/{name}");
    }
    for name in ["trap", "thread_regs"] {
        assert!(pal.contains(&format!("pub mod {name};")), "mod.rs: {name}");
    }
}

/// The files apply.sh copies into sys/pal/nonos: each by a `cp` line of its
/// own, or by a `for f in` loop whose body copies `$f.rs` there.
fn installed(apply: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut lines = apply.lines().map(str::trim);
    while let Some(line) = lines.next() {
        if let Some(rest) = line.strip_prefix("cp \"$HERE/sys/pal/nonos/") {
            if let Some((name, to)) = rest.split_once('"') {
                if to.trim() == format!("\"$SYS/pal/nonos/{name}\"") {
                    names.push(name.to_string());
                }
            }
        } else if let Some(list) = line.strip_prefix("for f in ") {
            let mut words = list.to_string();
            while let Some(head) = words.strip_suffix('\\') {
                words = format!("{head} {}", lines.next().unwrap_or(""));
            }
            let Some(words) = words.strip_suffix("; do") else { continue };
            if lines.next() == Some("cp \"$HERE/sys/pal/nonos/$f.rs\" \"$SYS/pal/nonos/$f.rs\"") {
                names.extend(words.split_whitespace().map(|w| format!("{w}.rs")));
            }
        }
    }
    names
}

#[test]
fn the_copy_loop_and_a_single_copy_both_install() {
    let apply = "for f in mod os \\\n  time; do\n  cp \"$HERE/sys/pal/nonos/$f.rs\" \"$SYS/pal/nonos/$f.rs\"\ndone\ncp \"$HERE/sys/pal/nonos/trap.rs\" \"$SYS/pal/nonos/trap.rs\"\n";
    assert_eq!(installed(apply), ["mod.rs", "os.rs", "time.rs", "trap.rs"]);
}
