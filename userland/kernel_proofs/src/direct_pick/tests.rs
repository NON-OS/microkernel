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
//! Every plan of up to four imports, each of three lengths at three places,
//! against every length asked: the read names an import exactly when the
//! plan holds one of that length, and then that one.

use super::rule::one_of_length;

fn plans(n: usize, out: &mut Vec<Vec<(u64, u64)>>) {
    if n == 0 {
        out.push(Vec::new());
        return;
    }
    let mut shorter = Vec::new();
    plans(n - 1, &mut shorter);
    for p in shorter {
        for lba in [100, 2000, 40_000] {
            for bytes in [512, 4096, 5_027_783_488] {
                let mut longer = p.clone();
                longer.push((lba, bytes));
                out.push(longer);
            }
        }
    }
}

#[test]
fn a_read_names_the_one_import_of_its_length_and_no_other() {
    let mut all = Vec::new();
    for n in 0..=4 {
        plans(n, &mut all);
    }
    let mut checked = 0;
    for plan in &all {
        for asked in [0, 512, 4096, 5_027_783_488, 1] {
            let of_length: Vec<_> = plan.iter().copied().filter(|&(_, b)| b == asked).collect();
            let want = if of_length.len() == 1 { Some(of_length[0]) } else { None };
            assert_eq!(one_of_length(plan, asked), want, "{plan:?} asked {asked}");
            checked += 1;
        }
    }
    assert!(checked > 30_000);
}

#[test]
fn two_imports_of_one_length_name_neither() {
    let plan = [(100, 4096), (2000, 512), (40_000, 4096)];
    assert_eq!(one_of_length(&plan, 4096), None);
    assert_eq!(one_of_length(&plan, 512), Some((2000, 512)));
}
