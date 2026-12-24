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

//! Every heap buffer a system call sizes from a value it does not fix
//! itself, under src/syscall as it ships, and what bounds it first. The
//! kernel heap ends as a panic does when it runs out (src/entry/oom.rs),
//! so a length a program chose reaches an infallible allocation only past
//! a check against a fixed cap, through a `.min` of one, or after the
//! space was reserved fallibly, where a heap that cannot hold it is
//! ENOMEM. A new buffer of that kind fails here until it is placed below
//! with its bound.

use std::path::{Path, PathBuf};

/// The file under src/syscall, the buffer, and the text that bounds it,
/// which comes before it in the file or in its size.
const SITES: &[(&str, &str, &str)] = &[
    ("dispatch/crypto/primitives/copy.rs", "vec![0u8; len as usize]", "len as usize > max"),
    ("dispatch/crypto/aead/copy.rs", "vec![0u8; len as usize]", "len as usize > max_len"),
    ("dispatch/crypto/random.rs", "vec![0u8; len as usize]", "len > 4096"),
    (
        "dispatch/router/admin/policy_push/string_arg.rs",
        "vec![0u8; value_len]",
        "value_len > STR_MAX",
    ),
    // The name and public area of a key the TPM made, not a length a
    // program gave.
    (
        "microkernel/device_proof/enroll/codec.rs",
        "Vec::with_capacity(NAME_LEN + p.area.len())",
        "p: &Public",
    ),
    ("microkernel/local_image.rs", ".resize(len, 0)", "take_buffer(len)"),
    (
        "microkernel/local_image/digest.rs",
        ".resize(bounce.len() + (size - bounce.len()).min(unit), 0u8)",
        "try_reserve_exact(size)",
    ),
    ("microkernel/store_read.rs", ".resize(len, 0u8)", "try_reserve_exact(len)"),
    ("microkernel/log_tail.rs", "vec![0u8; want]", ".min(crate::sys::serial::tail::KEPT)"),
    (
        "microkernel/data/user_obj.rs",
        ".resize(len as usize, 0u8)",
        "try_reserve_exact(len as usize)",
    ),
    ("microkernel/data/feed.rs", "vec![0u8; len.min(PIECE) as usize]", "len.min(PIECE)"),
    (
        "microkernel/data/read_bounce.rs",
        ".resize(bounce.len() + step, 0u8)",
        "try_reserve_exact(buf_len as usize)",
    ),
    ("microkernel/drive_read.rs", ".resize(len, 0u8)", "try_reserve_exact(len)"),
    ("microkernel/ipc/lookup.rs", "vec![0u8; name_len]", "name_len > NAME_MAX"),
    ("microkernel/ipc/register.rs", "vec![0u8; name_len]", "name_len > NAME_MAX"),
    // `copied` is called on both lengths only after `before_copy` held them.
    (
        "microkernel/workbench_consent/quote.rs",
        "vec![0u8; len]",
        "before_copy(receipt_len as usize, trailer_len as usize",
    ),
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/syscall")
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).expect("a source dir") {
        let p = e.expect("an entry").path();
        if p.is_dir() {
            walk(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

/// The code of `src`, line comments dropped, each line trimmed and joined
/// by a space, so a wrapped call reads as one.
fn code(src: &str) -> String {
    src.lines()
        .map(|l| l.split_once("//").map_or(l, |(c, _)| c).trim())
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
        .replace("( ", "(")
        .replace(" )", ")")
        .replace(",)", ")")
}

/// Whether `size` is fixed in the source: a literal or a constant.
fn fixed(size: &str) -> bool {
    let s = size.trim();
    !s.is_empty()
        && s.chars().all(|c| {
            c.is_ascii_uppercase()
                || c.is_ascii_digit()
                || c == '_'
                || c == ' '
                || c == '*'
                || c == '+'
        })
}

/// The argument of the call that opens at `open` in `s`, to its closing
/// bracket.
fn argument(s: &str, open: usize, close: char) -> &str {
    let mut depth = 0usize;
    for (i, c) in s[open..].char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => {
                depth -= 1;
                if depth == 0 {
                    debug_assert_eq!(c, close);
                    return &s[open + 1..open + i];
                }
            }
            _ => {}
        }
    }
    &s[open + 1..]
}

/// Every heap buffer of `src` sized by a value it does not fix itself.
fn buffers(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (at, _) in src.match_indices("vec![") {
        let whole = argument(src, at + 4, ']');
        if let Some((_, size)) = whole.rsplit_once(';') {
            if !fixed(size) {
                out.push(format!("vec![{whole}]"));
            }
        }
    }
    for head in ["Vec::with_capacity(", ".resize("] {
        for (at, _) in src.match_indices(head) {
            let whole = argument(src, at + head.len() - 1, ')');
            let size = if head == ".resize(" {
                whole.rsplit_once(',').map_or(whole, |(s, _)| s)
            } else {
                whole
            };
            if !fixed(size) {
                out.push(format!("{head}{whole})"));
            }
        }
    }
    out.sort();
    out
}

/// Whether the fn that holds `at` is private to its file and every call of
/// it comes after `bound`.
fn called_after(src: &str, at: usize, bound: &str) -> bool {
    let Some(def) = src[..at].rfind("fn ") else { return false };
    let name = &src[def + 3..];
    let name = &name[..name.find('(').unwrap_or(0)];
    if name.is_empty()
        || src[..def].trim_end().ends_with(')')
        || src[..def].trim_end().ends_with("pub")
    {
        return false;
    }
    let Some(by) = src.find(bound) else { return false };
    let calls: Vec<usize> = src
        .match_indices(&format!("{name}("))
        .map(|(i, _)| i)
        .filter(|&i| i != def + 3 && !src[..i].ends_with('.') && !src[..i].ends_with("::"))
        .collect();
    !calls.is_empty() && calls.iter().all(|&i| i > by)
}

fn sources() -> Vec<(String, String)> {
    let mut files = Vec::new();
    walk(&root(), &mut files);
    files.sort();
    files
        .into_iter()
        .map(|f| {
            let rel = f.strip_prefix(root()).expect("under src/syscall").display().to_string();
            (rel, code(&std::fs::read_to_string(&f).expect("source")))
        })
        .collect()
}

#[test]
fn every_buffer_a_call_sizes_from_a_value_it_does_not_fix_is_held_here() {
    let mut found: Vec<(String, String)> = sources()
        .into_iter()
        .flat_map(|(f, s)| buffers(&s).into_iter().map(move |b| (f.clone(), b)))
        .collect();
    found.sort();
    let mut held: Vec<(String, String)> =
        SITES.iter().map(|(f, b, _)| (f.to_string(), b.to_string())).collect();
    held.sort();
    assert_eq!(found, held);
}

#[test]
fn each_is_bounded_before_it_is_taken() {
    let all = sources();
    for (file, buffer, bound) in SITES {
        let src = &all.iter().find(|(f, _)| f == file).unwrap_or_else(|| panic!("{file}")).1;
        let at = src.find(buffer).unwrap_or_else(|| panic!("{file}: {buffer}"));
        // The bound before the buffer, or in its size, as a `.min`; or before
        // every call of the private fn that takes the buffer.
        assert!(
            src[..at + buffer.len()].contains(bound) || called_after(src, at, bound),
            "{file}: {bound} comes before {buffer}"
        );
    }
}

#[test]
fn the_fixed_caps_are_small_beside_the_heap() {
    let read = |rel: &str| code(&std::fs::read_to_string(root().join(rel)).expect("source"));
    for (file, cap) in [
        (
            "dispatch/crypto/aead/constants.rs",
            "pub(super) const MAX_AEAD_PLAINTEXT: usize = 1024 * 1024;",
        ),
        ("dispatch/crypto/primitives/hkdf.rs", "const MAX_FRAME: usize = 784;"),
        ("dispatch/router/admin/policy_push/kinds.rs", "pub(super) const STR_MAX: usize = 63;"),
        ("microkernel/ipc/lookup.rs", "const NAME_MAX: usize = 64;"),
        ("microkernel/ipc/register.rs", "const NAME_MAX: usize = 64;"),
    ] {
        assert!(read(file).contains(cap), "{file}: {cap}");
    }
}

#[test]
fn the_reader_finds_a_buffer_a_program_sizes_and_passes_a_fixed_one() {
    let src = code(
        "fn a(n: usize) {\n    let x = vec![0u8; n]; // vec![0u8; m]\n    let y = vec![0u8; PAGE * 2];\n\
         let mut z = Vec::with_capacity(\n        n + 1,\n    );\n    z.resize(LEN, 0);\n    z.resize(n, 0u8);\n}",
    );
    assert_eq!(buffers(&src), [".resize(n, 0u8)", "Vec::with_capacity(n + 1)", "vec![0u8; n]"]);
}
