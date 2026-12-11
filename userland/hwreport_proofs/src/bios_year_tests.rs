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

//! The BIOS date of the firmware line cut to its year, so the report
//! carries no date of a day.

use crate::pure::smbios::year_only;

fn year(line: &str) -> Option<String> {
    let mut out = [0u8; 256];
    year_only(line.as_bytes(), &mut out).map(|b| String::from_utf8(b.to_vec()).unwrap())
}

#[test]
fn the_bios_date_is_cut_to_its_year() {
    let head = "[SMBIOS] 3.0 QEMU Standard PC (Q35 + ICH9, 2009), BIOS 0.0.0 (";
    for (date, want) in [
        ("02/06/2015", "2015"),
        ("2015-02-06", "2015"),
        ("2015", "2015"),
        ("2/6/2015", "-"),
        ("06 Feb 2015", "-"),
        ("", "-"),
    ] {
        let line = format!("{head}{date}), chassis 1");
        assert_eq!(year(&line), Some(format!("{head}{want}), chassis 1")), "{date}");
    }
    assert_eq!(
        year("[SMBIOS] 3.0 Q (x), chassis 1").as_deref(),
        Some("[SMBIOS] 3.0 Q (x), chassis 1")
    );
    assert_eq!(
        year("[SMBIOS] , BIOS 1 (02/06/2015").as_deref(),
        Some("[SMBIOS] , BIOS 1 (02/06/2015")
    );
    let mut small = [0u8; 8];
    assert_eq!(year_only(b"[SMBIOS] 3.0 Q", &mut small), None);
}
