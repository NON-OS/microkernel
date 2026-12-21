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

//! Any bytes as a DNS question a guest sends and as the head of an image a
//! guest runs, through the shipped readers (net/dns/name.rs and
//! call/spawn/exec_shebang.rs): a name is the labels the question holds,
//! dotted, and a `#!` line gives an interpreter with no blank in it, taken
//! from the first 127 bytes alone.

#![no_main]

use libfuzzer_sys::fuzz_target;
use nonos_capsule_linux_proofs::exec_shebang;
use nonos_capsule_linux_proofs::linux::net::dns::name;

fn question(msg: &[u8]) {
    let Some((got, next)) = name::read(msg) else { return };
    let (mut at, mut labels) = (name::QUESTION, Vec::new());
    while msg[at] != 0 {
        let len = msg[at] as usize;
        assert!(len <= 63);
        labels.push(&msg[at + 1..at + 1 + len]);
        at += 1 + len;
    }
    assert_eq!(next, at + 1);
    assert_eq!(got, labels.join(&b'.'));
    assert!(got.len() <= 255);
}

fn shebang(image: &[u8]) {
    let Some(i) = exec_shebang::parse(image) else { return };
    let head = &image[..image.len().min(127)];
    assert!(head.starts_with(b"#!"));
    let blank = |b: &u8| matches!(b, b' ' | b'\t' | b'\n');
    assert!(!i.path.is_empty() && !i.path.iter().any(blank));
    assert!(head.windows(i.path.len()).any(|w| w == i.path));
    if let Some(arg) = &i.arg {
        assert!(!arg.contains(&b'\n') && !blank(&arg[0]) && !blank(arg.last().unwrap()));
        assert!(head.windows(arg.len()).any(|w| w == &arg[..]));
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&pick, b)) = data.split_first() else { return };
    if pick & 1 == 0 {
        question(b);
    } else {
        shebang(b);
    }
});
