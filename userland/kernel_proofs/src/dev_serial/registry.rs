// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Every `tool_capsule!` registration of the kernel, read whatever its layout:
//! comments and whitespace go, the arguments split at top level. Its cfg and
//! the caps expression are evaluated for a given build. A cfg or caps term
//! this reader does not know fails the test rather than being guessed.

use super::read::{bare, cfg_of, split_top};

const DIR: &str = "../../src/userspace/tool_capsules";

/// The registry files, each with the feature its `mod` line is gated on.
const FILES: [(&str, Option<&str>); 5] = [
    ("apps.rs", Some("nonos-tool-capsules")),
    ("dev_tools.rs", None),
    ("lang_tests.rs", None),
    ("beam_tests.rs", None),
    ("compiled_tests.rs", None),
];

pub struct Entry {
    pub file: &'static str,
    pub name: String,
    pub features: Vec<String>,
    caps: Vec<String>,
}

/// A kernel build: its features, and whether it has capsule-serial-debug.
pub struct Build<'a> {
    pub features: &'a [&'a str],
    pub serial: bool,
}

impl Entry {
    pub fn built(&self, b: &Build) -> bool {
        self.features.iter().all(|f| b.features.contains(&f.as_str()))
    }

    /// The caps the entry asks in build `b`: the macro default is SANDBOX.
    pub fn asks(&self, b: &Build) -> u64 {
        let dev = b.features.contains(&"nonos-dev-attest");
        super::eval::eval(&self.caps.join("|"), b.serial, dev)
    }
}

/// Every registration of every registry file.
pub fn entries() -> Vec<Entry> {
    let mut out = Vec::new();
    for (file, gate) in FILES {
        let src = std::fs::read_to_string(format!("{DIR}/{file}")).expect(file);
        let code = bare(&src);
        let parts: Vec<&str> = code.split("tool_capsule!(").collect();
        for (i, part) in parts.iter().enumerate().skip(1) {
            let (mut depth, mut end) = (1i32, part.len());
            for (j, c) in part.char_indices() {
                depth += match c {
                    '(' => 1,
                    ')' => -1,
                    _ => 0,
                };
                if depth == 0 {
                    end = j;
                    break;
                }
            }
            let args = split_top(&part[..end]);
            /* Name, port, reply inbox, reply port, ELF, binary; then the caps terms. */
            assert!(args.len() >= 6 && args[5].starts_with('"'), "{file}: {args:?}");
            let mut features = cfg_of(parts[i - 1]);
            features.extend(gate.map(String::from));
            let name = args[0].trim_matches('"').to_string();
            let mut caps = args[6..].to_vec();
            if caps.is_empty() {
                caps.push("super::spec::SANDBOX_CAPS".into());
            }
            out.push(Entry { file, name, features, caps });
        }
    }
    out
}
