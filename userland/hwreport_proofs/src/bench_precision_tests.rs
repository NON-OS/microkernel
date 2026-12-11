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

//! Benchmark precision at the report writer and reader.

use nonos_hwreport::bench::{round, Bench};
use nonos_hwreport::parse::check;
use nonos_hwreport::report::Report;

fn wrap(lines: &str) -> String {
    let n = 3 + lines.lines().count();
    format!("NONOS-HWREPORT 1\nbuild c p\nposture confined\n{lines}end {n}\n")
}

#[test]
fn round_keeps_two_significant_digits_and_the_nearest() {
    for (v, want) in [
        (0, 0),
        (9, 9),
        (99, 99),
        (100, 100),
        (104, 100),
        (105, 110),
        (994, 990),
        (995, 1000),
        (3120, 3100),
        (6710, 6700),
        (12_345, 12_000),
        (u64::MAX, 18_000_000_000_000_000_000),
    ] {
        assert_eq!(round(v), want, "{v}");
    }
    for v in (0..2_000_000u64).chain((0..64).map(|s| 1u64 << s)) {
        let r = round(v);
        let p = 10u64.pow((v.max(1).ilog10()).saturating_sub(1));
        assert!(r.abs_diff(v) * 2 <= p, "{v} {r}");
        assert_eq!(round(r), r, "{v}");
        let sig = r.to_string().trim_end_matches('0').len();
        assert!(sig <= 2, "{v} {r}");
    }
}

#[test]
fn a_bench_is_written_rounded_and_only_a_rounded_figure_parses() {
    let mut buf = vec![0u8; 512];
    let mut r = Report::new(&mut buf, b"c", b"p", false);
    assert!(r.bench(&Bench { kind: 0, value: 23_456, runs: 9 }));
    let (n, _) = r.finish();
    let text = String::from_utf8(buf[..n].to_vec()).unwrap();
    assert!(text.contains("\nbench mem-read 23000 MB/s 9\n"), "{text}");
    for (value, good) in
        [("23000", true), ("23456", false), ("120", true), ("123", false), ("99", true)]
    {
        let line = format!("bench mem-read {value} MB/s 1\n");
        assert_eq!(check(wrap(&line).as_bytes()).is_ok(), good, "{value}");
    }
}
