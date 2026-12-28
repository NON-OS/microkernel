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

//! The Python image's python and pip, and the gcc image's make, in a run of
//! the image: the tree's own /usr/bin/python3 (3.12, a file) and
//! /usr/bin/make stay where they are, and the image keeps its link to
//! python3.14 and its make under the box. In a run of the image, python,
//! python3 and the `#!/usr/bin/python3` of pip and pip3 reach 3.14, and
//! make the image's; in any other run every one is the tree's.

use super::links::Links;
use super::links_box::{overlay, BOX};
use super::links_own::hold;
use crate::linux::file::key;
use crate::linux::file::store::holding;

/// The tree's table, the userland's own lines first, then the image's
/// box link as its install adds it.
const TABLE: &[u8] = b"/usr/bin/python /usr/bin/python3\n\
/usr/bin/python3.12 /usr/bin/python3\n\
/usr/lib/nonos-box/usr/bin/python3 /usr/bin/python3.14\n";

fn table() {
    holding(&[(key(b"/etc/nonos-links").as_bytes(), TABLE)]);
}

fn walk(l: &Links, p: &str) -> String {
    String::from_utf8(l.follow(p.as_bytes().to_vec(), true)).unwrap()
}

/// pip's first line, as py3-pip writes it.
const PIP: &str = "/usr/bin/python3";

#[test]
fn python_python3_pip_and_pip3_reach_the_image_s_python_in_its_run() {
    table();
    hold(&[b"/usr/lib/nonos-box/usr/bin/python3", b"/usr/lib/nonos-box/usr/bin/make"]);
    let l = Links::try_load().unwrap();
    assert_eq!(walk(&l, "/usr/bin/python3"), "/usr/bin/python3.14");
    assert_eq!(walk(&l, "/usr/bin/python"), "/usr/bin/python3.14");
    // pip and pip3 are the image's own files; their `#!` line is what runs.
    assert_eq!(walk(&l, "/usr/bin/pip"), "/usr/bin/pip");
    assert_eq!(walk(&l, "/usr/bin/pip3"), "/usr/bin/pip3");
    assert_eq!(walk(&l, PIP), "/usr/bin/python3.14", "pip's interpreter");
    assert_eq!(walk(&l, "/usr/bin/make"), "/usr/lib/nonos-box/usr/bin/make");
    hold(&[]);
}

#[test]
fn every_other_run_meets_the_tree_s_own_programs() {
    table();
    hold(&[]);
    let l = Links::try_load().unwrap();
    assert_eq!(walk(&l, "/usr/bin/python3"), "/usr/bin/python3");
    assert_eq!(walk(&l, "/usr/bin/python"), "/usr/bin/python3");
    assert_eq!(walk(&l, PIP), "/usr/bin/python3", "pip's interpreter is the tree's 3.12");
    assert_eq!(walk(&l, "/usr/bin/make"), "/usr/bin/make");
}

#[test]
fn only_a_program_straight_in_a_bin_directory_is_stood_in_for() {
    let held: Vec<Vec<u8>> = [
        &b"/usr/lib/nonos-box/usr/bin/make"[..],
        b"/usr/lib/nonos-box/bin/sh",
        b"/usr/lib/nonos-box/usr/sbin/iptables",
        b"/usr/lib/nonos-box/sbin/route",
        b"/usr/lib/nonos-box/etc/passwd",
        b"/usr/lib/nonos-box/etc/ssl/cert.pem",
        b"/usr/lib/nonos-box/usr/bin/sub/x",
        b"/usr/lib/nonos-box/usr/bin/",
        b"/usr/lib/nonos-box/usr/bin/big/../2",
        b"/usr/lib/nonos-boxer/usr/bin/make",
        b"/usr/bin/make",
    ]
    .iter()
    .map(|p| p.to_vec())
    .collect();
    let out: Vec<(String, String)> = overlay(&held)
        .into_iter()
        .map(|(a, b)| (String::from_utf8(a).unwrap(), String::from_utf8(b).unwrap()))
        .collect();
    let want = [
        ("/usr/bin/make", "/usr/lib/nonos-box/usr/bin/make"),
        ("/bin/sh", "/usr/lib/nonos-box/bin/sh"),
        ("/usr/sbin/iptables", "/usr/lib/nonos-box/usr/sbin/iptables"),
        ("/sbin/route", "/usr/lib/nonos-box/sbin/route"),
    ];
    let want: Vec<(String, String)> =
        want.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
    assert_eq!(out, want);
    assert_eq!(BOX, b"/usr/lib/nonos-box");
}
