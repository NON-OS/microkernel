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

//! An older signed index is refused once a newer one was taken
//! (NKA-2026-120): the rule exhaustively, the Release Date against an
//! independent calendar, the APKINDEX age, and the loaders' order.

use super::deb::release_date::release_date;
use super::index_age::{admit, decode, encode, newest_build, raised};

#[test]
fn an_index_older_than_the_kept_mark_is_refused_and_the_mark_never_drops() {
    let marks = core::iter::once(None).chain((0..64u64).map(Some));
    for kept in marks {
        for seen in 0..64u64 {
            assert_eq!(admit(kept, seen), kept.is_none_or(|k| seen >= k), "{kept:?} {seen}");
            let up = raised(kept, seen);
            assert!(up >= seen && kept.is_none_or(|k| up >= k));
            assert!(up == seen || Some(up) == kept);
            assert_eq!(decode(&encode(up)), Some(up));
        }
    }
    assert_eq!(decode(&[0; 7]), None);
    assert_eq!(decode(&[0; 9]), None);
}

#[test]
fn a_replayed_release_is_refused_after_a_newer_one() {
    let newer = release_date("Origin: Kali\nDate: Sat, 08 Nov 2025 10:21:56 UTC\n").unwrap_or(0);
    let older = release_date("Date: Thu, 29 Feb 2024 23:59:59 UTC\nSuite: x\n").unwrap_or(0);
    assert_eq!((newer, older), (1_762_597_316, 1_709_251_199));
    let kept = Some(raised(None, newer));
    assert!(!admit(kept, older));
    assert!(admit(kept, newer));
}

#[test]
fn a_date_that_does_not_read_whole_in_utc_is_no_date() {
    for text in [
        "Suite: x\n",
        "Date: Sat, 08 Nov 2025 10:21:56 +0100\n",
        "Date: Sat, 08 Nov 2025 10:21:56\n",
        "Date: Sat, 08 Nov 2025 10:21:56 UTC extra\n",
        "Date: Wed, 29 Feb 2023 00:00:00 UTC\n",
        "Date: Sat, 31 Nov 2025 00:00:00 UTC\n",
        "Date: Sat, 08 Nov 1969 00:00:00 UTC\n",
        "Date: Sat, 08 Nov 2025 24:00:00 UTC\n",
        "Date: Sat, 08 Nov 2025 10:21 UTC\n",
        "Date: Sat, 08 Nov 2025 10:21:56:00 UTC\n",
        "Date: Sat, 08 Foo 2025 10:21:56 UTC\n",
        "Suite: x\n\nDate: Sat, 08 Nov 2025 10:21:56 UTC\n",
    ] {
        assert_eq!(release_date(text), None, "{text}");
    }
    assert_eq!(release_date("Date: 01 Jan 1970 00:00:00 GMT\n"), Some(0));
}

/// Every day from 1970 to 2200 at noon, against days-from-civil.
#[test]
fn every_day_reads_as_the_calendar_says() {
    const M: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let mut day = 0u64;
    for y in 1970..2200u32 {
        let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
        for (m, name) in M.iter().enumerate() {
            let len = [31, 28 + u32::from(leap), 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m];
            for d in 1..=len {
                assert_eq!(civil(y, m as u32 + 1, d), day);
                let text = format!("Date: Mon, {d:02} {name} {y} 12:00:00 UTC\n");
                assert_eq!(release_date(&text), Some(day * 86_400 + 43_200), "{text}");
                day += 1;
            }
        }
    }
}

/// The days_from_civil of Howard Hinnant, written apart from those of the capsule.
fn civil(y: u32, m: u32, d: u32) -> u64 {
    let y = i64::from(y) - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (i64::from(m) + 9) % 12;
    let doy = (153 * mp + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    (era * 146_097 + doe - 719_468) as u64
}

#[test]
fn an_apkindex_is_as_old_as_its_newest_build() {
    let index = b"P:a\nt:1700000000\n\nP:b\nt:1750000000\n\nP:c\nt:17x\nt:\n";
    assert_eq!(newest_build(index), Some(1_750_000_000));
    assert_eq!(newest_build(b"P:a\nV:1\n"), None);
    assert_eq!(newest_build(b"t:99999999999999999999\n"), None);
}

#[test]
fn the_loaders_ask_the_mark_before_taking_and_raise_it_after() {
    let deb = include_str!("../../../capsule_linux/src/linux/install/deb/index.rs");
    let at = |s: &str| deb.find(s).unwrap_or(usize::MAX);
    assert!(at("may_take(&key") < at("let sums = sums(&text)"));
    assert!(at("out.extend") < at("took(&key, date)") && at("took(&key, date)") < usize::MAX);
    let apk = include_str!("../../../capsule_linux/src/linux/install/get/index.rs");
    let at = |s: &str| apk.find(s).unwrap_or(usize::MAX);
    assert!(at("may_take(&key") < at("index.add(e.body, at)"));
    assert!(at("ages.push") < at("took(key, *age)") && at("took(key, *age)") < usize::MAX);
}
