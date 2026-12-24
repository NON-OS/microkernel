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

//! A refused PCI interrupt route (boot/prt_words.rs): each reason has its
//! own words, the line names the entry and the bridge's table and says the
//! other routes are kept.

#[path = "../../capsule_acpi/src/boot/prt_words.rs"]
mod prt_words;

use nonos_aml::platform::PrtWhy;
use prt_words::{why, HEAD, KEPT, LINK, REFUSED, TOO_MANY, TOO_MANY_END, UNDER};

fn text(b: &[u8]) -> &str {
    core::str::from_utf8(b).unwrap()
}

#[test]
fn every_reason_has_its_own_words() {
    let all = [
        PrtWhy::NotPackage,
        PrtWhy::TooFew,
        PrtWhy::NotInteger,
        PrtWhy::WideAddress,
        PrtWhy::NoSuchPin,
        PrtWhy::BadSource,
    ];
    let mut seen = vec![LINK];
    for w in all {
        assert!(!seen.contains(&why(w)), "{w:?} has its own words");
        assert!(text(why(w)).starts_with("it") || text(why(w)).starts_with("its"), "{w:?}");
        seen.push(why(w));
    }
    assert!(text(LINK).contains("(_CRS)"));
}

#[test]
fn a_refused_route_names_its_entry_and_its_table_and_what_is_kept() {
    let line = format!(
        "{}3{}\\_SB_.PCI0{}{}{}",
        text(HEAD),
        text(UNDER),
        text(REFUSED),
        text(why(PrtWhy::NoSuchPin)),
        text(KEPT)
    );
    assert_eq!(
        line,
        "The PCI interrupt route at entry 3 of \\_SB_.PCI0's routing table (_PRT) was refused: \
         its pin is past the fourth (INTD); the bridge's other routes are kept"
    );
    assert!(line.len() < 256);
    let many = format!("9 {}512{}\\_SB_.PCI0", text(TOO_MANY), text(TOO_MANY_END));
    assert!(many.starts_with("9 PCI interrupt routes past the first 512 refused"), "{many}");
}
