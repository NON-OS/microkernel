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

//! Which program an install records (install/market/choose.rs): by name with
//! no policy, by the bytes a market policy names with one.

use crate::install::market::choose::{choose_from, lands_held};

const ELF: &[u8] = b"\x7fELF wallet";
const DAEMON: &[u8] = b"\x7fELF daemon";

fn h(b: &[u8]) -> [u8; 32] {
    *blake3::hash(b).as_bytes()
}

fn pick<'a>(files: &[(&'a [u8], &'a [u8])], name: &str, want: Option<&[u8]>) -> Option<&'a [u8]> {
    choose_from(files, name.as_bytes(), want.map(h).as_ref(), h, false)
}

fn pick_anywhere<'a>(files: &[(&'a [u8], &'a [u8])], want: &[u8]) -> Option<&'a [u8]> {
    choose_from(files, b"nonos-image-libreoffice", Some(&h(want)), h, true)
}

const SOFFICE: &[u8] = b"\x7fELF soffice.bin";

/* An image's listing binds to its program at any path: LibreOffice's
 * soffice.bin, under usr/lib, where only scripts are in usr/bin. */
#[test]
fn an_image_binds_to_the_program_its_policy_names_at_any_path() {
    let f: &[(&[u8], &[u8])] = &[
        (b"usr/bin/soffice", b"#!/bin/sh"),
        (b"usr/lib/libreoffice/program/oosplash", DAEMON),
        (b"usr/lib/libreoffice/program/soffice.bin", SOFFICE),
    ];
    assert_eq!(pick_anywhere(f, SOFFICE), Some(&b"usr/lib/libreoffice/program/soffice.bin"[..]));
    assert_eq!(pick(f, "libreoffice", Some(SOFFICE)), None, "outside usr/bin only for an image");
    assert_eq!(pick_anywhere(f, b"\x7fELF other"), None, "bytes it does not carry bind nothing");
    let script: &[(&[u8], &[u8])] = &[(b"usr/lib/x", b"#!/bin/sh")];
    assert_eq!(pick_anywhere(script, b"#!/bin/sh"), None, "never a script");
    let replaced: &[(&[u8], &[u8])] = &[(b"usr/lib/p", SOFFICE), (b"usr/lib/p", DAEMON)];
    assert_eq!(pick_anywhere(replaced, SOFFICE), None, "the last copy is the one that lands");
}

#[test]
fn with_no_policy_the_own_name_then_the_first_elf() {
    let f: &[(&[u8], &[u8])] = &[(b"usr/bin/a", DAEMON), (b"usr/bin/monero", b"#!/bin/sh")];
    assert_eq!(pick(f, "monero", None), Some(&b"usr/bin/monero"[..]), "own name, ELF or not");
    assert_eq!(pick(f, "other", None), Some(&b"usr/bin/a"[..]));
    let none: &[(&[u8], &[u8])] = &[(b"usr/share/x", ELF), (b"usr/bin/s", b"#!")];
    assert_eq!(pick(none, "x", None), None);
}

#[test]
fn a_policy_records_the_program_whose_bytes_it_names() {
    let f: &[(&[u8], &[u8])] = &[
        (b"usr/bin/monero-blockchain-ancestry", DAEMON),
        (b"usr/bin/monero-wallet-cli", ELF),
        (b"usr/bin/monerod", DAEMON),
    ];
    assert_eq!(pick(f, "monero", Some(ELF)), Some(&b"usr/bin/monero-wallet-cli"[..]));
    assert_eq!(pick(f, "monero", Some(DAEMON)), Some(&b"usr/bin/monero-blockchain-ancestry"[..]));
    assert_eq!(pick(f, "monero", Some(b"\x7fELF not here")), None, "bind then refuses");
}

#[test]
fn the_own_name_wins_among_equal_bytes_and_the_last_copy_counts() {
    let f: &[(&[u8], &[u8])] = &[(b"usr/bin/a", ELF), (b"usr/bin/tool", ELF)];
    assert_eq!(pick(f, "tool", Some(ELF)), Some(&b"usr/bin/tool"[..]));
    let over: &[(&[u8], &[u8])] =
        &[(b"usr/bin/w", ELF), (b"usr/bin/w", DAEMON), (b"usr/bin/x", ELF)];
    assert_eq!(
        pick(over, "p", Some(ELF)),
        Some(&b"usr/bin/x"[..]),
        "w's bytes are its last copy's"
    );
    let outside: &[(&[u8], &[u8])] = &[(b"usr/lib/w", ELF), (b"usr/bin/s", b"not an ELF")];
    assert_eq!(pick(outside, "p", Some(ELF)), None);
    assert_eq!(pick(outside, "p", Some(b"not an ELF")), None, "only an ELF is a program");
}

/* An image's compiler stands beside the program its policy binds to, in the
 * same member (go's under usr/lib/go/pkg/tool). Held, it would wait for a
 * policy that is never bound to it, and go could start none of its tools. */
#[test]
fn of_an_image_only_the_program_its_policy_binds_to_lands_held() {
    let go: &[u8] = b"usr/lib/go/bin/go";
    let compile: &[u8] = b"usr/lib/go/pkg/tool/linux_amd64/compile";
    let f: &[(&[u8], &[u8])] = &[(go, ELF), (b"usr/lib/go/bin/gofmt", DAEMON), (compile, DAEMON)];
    let bound = pick_anywhere(f, ELF);
    let held: Vec<&[u8]> =
        f.iter().map(|(n, _)| *n).filter(|n| lands_held(n, bound, true)).collect();
    assert_eq!(held, [go]);
    assert!(!lands_held(go, None, true), "a policy naming none of its bytes holds none");
}

#[test]
fn every_program_of_a_package_lands_held() {
    let wallet: &[u8] = b"usr/bin/monero-wallet-cli";
    assert!(lands_held(wallet, Some(wallet), false));
    assert!(lands_held(b"usr/bin/monerod", Some(wallet), false), "no policy binds to it");
}
