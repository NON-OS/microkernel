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

//! The syscall entry's saved frame, and the exit path that restores it.
//! The entry saves every user register it can clobber; the exit puts each
//! one back from that frame, in reverse, with nothing called in between,
//! so a system call returns with exactly the registers the program had
//! but rax, rcx and r11, which the ABI gives it (signal-delivery step 2).

const ENTRY: &str = include_str!("../../../src/arch/x86_64/asm/syscall.S");
const FRAME_INC: &str = include_str!("../../../src/arch/x86_64/asm/syscall_frame.inc");

/// The words syscall_entry_asm saves, lowest address first: its SAVE and
/// SAVE_PAD lines in reverse.
fn saved_words() -> Vec<String> {
    let entry = &ENTRY[ENTRY.find("syscall_entry_asm:").expect("entry label")..];
    let mut words: Vec<String> = Vec::new();
    for line in entry.lines().map(str::trim) {
        if line.starts_with(".if FRAME_SAVED") {
            break;
        }
        if let Some(reg) = line.strip_prefix("SAVE ") {
            words.push(reg.trim().to_string());
        } else if line == "SAVE_PAD" {
            words.push("pad".to_string());
        }
    }
    words.reverse();
    words
}

/// What the exit path does after syscall_handler returns, up to the
/// RFLAGS fix-up: each `pop` names its register, each `add rsp, 8` drops a
/// pad, and anything else is kept as written.
fn restored_words() -> Vec<String> {
    let exit = &ENTRY[ENTRY.find("call    syscall_handler").expect("the call")..];
    let mut words = Vec::new();
    let mut in_comment = false;
    for line in exit.lines().skip(1).map(str::trim) {
        if in_comment || line.starts_with("/*") {
            in_comment = !line.ends_with("*/");
            continue;
        }
        if line.is_empty() {
            continue;
        }
        if line == "push    rax" {
            break;
        }
        words.push(match line.split_whitespace().collect::<Vec<_>>().as_slice() {
            ["pop", reg] => reg.to_string(),
            ["add", "rsp,", "8"] => "pad".to_string(),
            ["add", "rsp,", "0x20"] => "args+rax".to_string(),
            _ => line.to_string(),
        });
    }
    words
}

#[test]
fn the_saved_frame_is_syscall_frame_words_long() {
    let saved = saved_words();
    let words: usize = FRAME_INC
        .lines()
        .find_map(|l| l.trim().strip_prefix(".set SYSCALL_FRAME_WORDS,"))
        .expect("SYSCALL_FRAME_WORDS")
        .trim()
        .parse()
        .unwrap();
    assert_eq!(saved.len(), words, "{saved:?}");
}

#[test]
fn the_return_path_restores_exactly_what_the_entry_saved() {
    // The entry saved, lowest address first, rax then r8 and on. The return
    // value stays in rax, so its slot is dropped with the arguments; every
    // other word comes back in the order it was pushed, reversed, and
    // nothing is called in between (NKA-2026-031: the signal hook that ran
    // here once read the callee-saved five live).
    let mut expected = vec!["args+rax".to_string()];
    expected.extend(saved_words().into_iter().skip(1));
    assert_eq!(restored_words(), expected);
    assert!(!ENTRY.contains("syscall_return_signal_hook"));
}
