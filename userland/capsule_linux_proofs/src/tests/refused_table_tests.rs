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

//! The calls refused on purpose (the tables of serve/refused_own.rs,
//! refused_gone.rs and refused_absent.rs) and the table the
//! personality page shows of them name the same calls with the same errno,
//! so the page says what a guest is answered.

const CODE: [&str; 3] = [
    include_str!("../../../capsule_linux/src/linux/serve/refused_own.rs"),
    include_str!("../../../capsule_linux/src/linux/serve/refused_gone.rs"),
    include_str!("../../../capsule_linux/src/linux/serve/refused_absent.rs"),
];
const PAGE: &str = include_str!("../../../../docs/userland/linux-personality-calls.md");

fn in_code() -> Vec<(String, &'static str)> {
    CODE.iter()
        .flat_map(|table| table.lines())
        .filter(|l| l.trim_start().starts_with('(') && l.contains(", \""))
        .map(|l| {
            let errno = if l.contains("ENOSYS") { "ENOSYS" } else { "EPERM" };
            let name = l.split('"').nth(1).unwrap().split(':').next().unwrap();
            (String::from(name), errno)
        })
        .collect()
}

fn on_page() -> Vec<(String, &'static str)> {
    let mut out = Vec::new();
    for row in PAGE.lines().filter(|l| l.contains("| `EPERM` |") || l.contains("| `ENOSYS` |")) {
        let errno = if row.contains("| `ENOSYS` |") { "ENOSYS" } else { "EPERM" };
        let calls = row.split('|').nth(1).unwrap();
        out.extend(calls.split('`').skip(1).step_by(2).map(|n| (String::from(n), errno)));
    }
    out
}

#[test]
fn the_page_and_the_code_refuse_the_same_calls_the_same_way() {
    let mut code = in_code();
    let mut page = on_page();
    code.sort();
    page.sort();
    assert_eq!(code.len(), 117, "the refusals counted on the page");
    assert_eq!(code, page);
}
