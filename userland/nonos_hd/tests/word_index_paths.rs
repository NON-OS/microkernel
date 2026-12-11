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

//! The word lookup refuses what is not a word, and its release code has no
//! forward conditional jump: only the loop over the list branches back.

use nonos_hd::bip39::word_index;
#[cfg(target_arch = "x86_64")]
use std::process::Command;

#[test]
fn words_that_are_not_on_the_list_are_refused() {
    let refused = [
        "a",
        "ab",
        "aban",
        "abando",
        "abandonn",
        "abandonabandon",
        "abstractly",
        "qwer",
        "@bandon",
        "ab ndon",
        "zoo1",
        "zzzzzzzz",
        "\u{0}\u{0}\u{0}",
        "abandon\u{0}",
    ];
    for w in refused {
        assert_eq!(word_index(w.as_bytes()), None, "{w:?}");
    }
    assert_eq!(word_index(b"abandon"), Some(0));
    assert_eq!(word_index(b"ZOO"), Some(2047));
    assert_eq!(word_index(b"abstract"), Some(7));
}

#[cfg(target_arch = "x86_64")]
#[test]
fn the_lookup_has_no_forward_conditional_jump() {
    let src = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    let dir = std::env::temp_dir().join(format!("nonos_hd_word_index_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a temporary directory");
    let root = dir.join("lib.rs");
    std::fs::write(
        &root,
        format!(
            "#[path = \"{src}/wordlist.rs\"] mod wordlist;\n\
             #[path = \"{src}/bip39/word_index.rs\"] mod word_index;\n\
             #[no_mangle] pub fn lookup(w: &[u8]) -> Option<u16> {{ word_index::word_index(w) }}\n"
        ),
    )
    .expect("the probe source");
    let out = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
        .args(["--edition=2021", "--crate-type=cdylib", "-Copt-level=3", "--emit=asm", "-o", "-"])
        .arg(&root)
        .output()
        .expect("compile the probe");
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let asm = String::from_utf8(out.stdout).expect("assembly text");
    let body: Vec<&str> = asm
        .lines()
        .skip_while(|l| !l.starts_with("lookup:"))
        .take_while(|l| !l.contains(".cfi_endproc"))
        .collect();
    assert!(!body.is_empty(), "lookup missing");
    let labels: Vec<&str> = body.iter().filter_map(|l| l.strip_suffix(':')).collect();
    for (at, line) in body.iter().enumerate() {
        let mut parts = line.split_whitespace();
        let (Some(op), Some(target)) = (parts.next(), parts.next()) else { continue };
        if !op.starts_with('j') || op == "jmp" {
            continue;
        }
        let back = labels.contains(&target)
            && body[..at].iter().any(|l| l.strip_suffix(':') == Some(target));
        assert!(back, "a forward conditional jump: {line}");
    }
}
