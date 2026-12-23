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

//! The Devices card of About, built from the census lines the kernel rule
//! writes (census_tests.rs holds the rule and its sets).

use super::{census, laptop, line, reasons, summary, vm, when, Battery, Facts};

#[path = "../../capsule_about/src/about/data/census.rs"]
mod about;

fn about_rows(f: &Facts) -> Vec<(String, String)> {
    let mut text = Vec::new();
    let c = census(f);
    for (r, why) in c.rows.iter().zip(reasons(f, &c)) {
        text.extend(line(r, why));
        text.push(b'\n');
    }
    text.extend(summary(f));
    text.push(b'\n');
    let mut buf = [0u8; about::VALUE];
    text.split(|b| *b == b'\n')
        .filter_map(|l| {
            let (label, n) = about::row(l, &mut buf)?;
            Some((String::from_utf8_lossy(label).into(), String::from_utf8_lossy(&buf[..n]).into()))
        })
        .collect()
}

/// The Devices lines of the Proofs window, from the lines of the kernel: one row a class and
/// the verdict, a missing one with its reason, a held one as present.
#[test]
fn about_shows_each_class_and_why_from_the_kernels_lines() {
    let green = about_rows(&laptop());
    assert_eq!(green.len(), 12, "eleven classes and the verdict");
    assert_eq!(green[0], ("Battery".into(), "Up".into()));
    assert_eq!(
        green[3],
        (
            "Thermal zones".into(),
            "Present, not read: zones declared; their temperatures are the ACPI capsule's own"
                .into()
        )
    );
    assert_eq!(green[11], ("Census".into(), "Every device up".into()));
    let red = about_rows(&Facts { battery: Battery::Unread, ..laptop() });
    assert_eq!(red[0], ("Battery".into(), "Missing: present, its charge not read".into()));
    assert_eq!(red[11], ("Census".into(), "1 device missing".into()));
    let vm = about_rows(&vm());
    assert_eq!(vm[0], ("Battery".into(), "None".into()));
}

/// MkBootCensus hands back whole lines only: a buffer too small for all of
/// them takes those that fit, never half of one.
#[test]
fn a_short_buffer_takes_whole_lines() {
    let text = b"[CENSUS] battery up expected=1 up=1\n[CENSUS] ac up expected=1 up=1\n";
    assert_eq!(when::whole_lines(text, 1_000), text.len());
    assert_eq!(when::whole_lines(text, 40), 36, "the first line and its newline");
    assert_eq!(when::whole_lines(text, 10), 0);
}
