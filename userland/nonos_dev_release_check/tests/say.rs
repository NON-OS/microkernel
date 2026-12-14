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
//! Every refusal has a plain sentence for the window, which names the link
//! and field of a failed receipt step and says that nothing was enrolled.

use nonos_dev_release_check::{sentence, Refused};
use nonos_receipt::Link;
use nonos_receipt_check::Why;

fn all() -> Vec<Refused> {
    vec![
        Refused::Package,
        Refused::Trailer,
        Refused::NoReceiptNamed,
        Refused::ReceiptHash,
        Refused::ReceiptStep { link: Link::Proofs, field: "sorry_count", why: Why::OutOfRange(1) },
        Refused::ReceiptOtherElf,
        Refused::ReceiptOtherTrailer,
        Refused::ReceiptOtherPublisher,
        Refused::Capabilities,
        Refused::NoRootNamed,
        Refused::NotAppSlot,
        Refused::NoFold,
    ]
}

#[test]
fn each_refusal_has_its_own_plain_sentence() {
    let said: Vec<String> = all().iter().map(sentence).collect();
    for (r, s) in all().iter().zip(&said) {
        assert!(s.ends_with(" Nothing was enrolled."), "{r:?}: {s}");
        assert!(s.starts_with("The "), "{r:?}: {s}");
        assert!(!s.contains('\u{27}') && !s.contains('\u{2014}'), "{r:?}: {s}");
        assert!(s.is_ascii(), "{r:?}: {s}");
        assert_eq!(said.iter().filter(|t| *t == s).count(), 1, "{s}");
    }
    assert_eq!(
        said[4],
        "The build receipt fails its proofs check, at sorry_count. Nothing was enrolled."
    );
}

#[test]
fn the_steps_run_in_order() {
    let steps: Vec<u8> = all().iter().map(Refused::step).collect();
    assert_eq!(steps, [1, 2, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5]);
}
