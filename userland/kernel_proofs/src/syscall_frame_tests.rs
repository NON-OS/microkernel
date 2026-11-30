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

//! The frame the syscall-return signal hook reads is the frame the entry
//! saved (NKA-2026-031). The hook once read rbx and r12-r15 from live
//! registers three Rust frames deep, where they held kernel values; it now
//! reads every user register from `SyscallSavedFrame`. These tests hold that
//! struct's field order to the entry's push order in syscall.S, and its
//! length to SYSCALL_FRAME_WORDS, so the two cannot drift apart.

const ENTRY: &str = include_str!("../../../src/arch/x86_64/asm/syscall.S");
const FRAME_INC: &str = include_str!("../../../src/arch/x86_64/asm/syscall_frame.inc");
const HOOK: &str = include_str!("../../../src/arch/x86_64/syscall/manager/signal_return.rs");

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

/// The u64 words of `SyscallSavedFrame`, in field order, an array field
/// counted as that many words of its name.
fn struct_words() -> Vec<String> {
    let body = &HOOK[HOOK.find("pub struct SyscallSavedFrame {").expect("struct")..];
    let body = &body[..body.find('}').expect("struct end")];
    let mut words = Vec::new();
    for line in body.lines().skip(1).map(str::trim).filter(|l| l.starts_with("pub ")) {
        let (name, ty) = line.trim_start_matches("pub ").trim_end_matches(',').split_once(':').unwrap();
        let ty = ty.trim();
        let count = match ty.strip_prefix("[u64; ").and_then(|t| t.strip_suffix(']')) {
            Some(n) => n.trim().parse().unwrap(),
            None => {
                assert_eq!(ty, "u64", "field {name}");
                1
            }
        };
        words.extend(std::iter::repeat_n(name.trim().to_string(), count));
    }
    words
}

#[test]
fn the_hook_frame_is_the_saved_frame_word_for_word() {
    let saved = saved_words();
    let words: usize = FRAME_INC
        .lines()
        .find_map(|l| l.trim().strip_prefix(".set SYSCALL_FRAME_WORDS,"))
        .expect("SYSCALL_FRAME_WORDS")
        .trim()
        .parse()
        .unwrap();
    assert_eq!(saved.len(), words, "{saved:?}");
    assert_eq!(struct_words(), saved);
}

#[test]
fn the_hook_reads_no_register_live_but_the_user_stack_pointer() {
    let code = &HOOK[HOOK.find("fn capture_user_context").expect("capture")..];
    for reg in ["rbx", "r12", "r13", "r14", "r15"] {
        assert!(!code.contains(&format!("\"mov {{0}}, {reg}\"")), "{reg} read live");
        assert!(code.contains(&format!("{reg}: frame.{reg}")), "{reg} not from the frame");
    }
}
