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

//! Hold enrolment, the boot checks and the independent transcript reader to one format.

use nonos_boot_measure::gate::{kernel_membership, membership, BootError};
use nonos_proof_verify::{check_v4, read_transcript, Proof, Refused, HEADER, NATIVE_HEADER};

use crate::native::enroll_native;
use crate::slot::Slot;
use crate::transcript::{recompute, render_native};

#[test]
fn the_producer_and_readers_agree_on_native_boot_slots() {
    let boot = [11; 32];
    let kernel = [12; 32];
    let slots = [Slot::Bootloader(boot), Slot::Kernel(kernel)];
    let seed = [13; 32];
    let policy = enroll_native(&slots, &seed).expect("enrolment");
    let transcript = render_native(&slots, &seed, &policy.root);
    let read = read_transcript(&transcript).expect("independent transcript check");

    assert_eq!(recompute(&transcript), Ok(policy.root));
    assert_eq!(read.root, policy.root);
    assert_eq!(membership(&policy.root, &boot, &policy.trailers[0]), Err(BootError::ProofRequired));
    assert_eq!(
        kernel_membership(&policy.root, &kernel, &policy.trailers[1]),
        Err(BootError::ProofRequired)
    );
    for (slot, trailer) in read.slots.iter().zip(&policy.trailers) {
        assert_eq!(
            check_v4(&read.root, slot.kind(), &slot.context(), trailer, false),
            Err(Refused::PathOnlyRefused)
        );
        assert_eq!(
            check_v4(&read.root, slot.kind(), &slot.context(), trailer, true),
            Ok(Proof::PathOnly)
        );
    }

    let legacy_header = transcript.replacen(NATIVE_HEADER, HEADER, 1);
    assert!(read_transcript(&legacy_header).is_err());
    let other = enroll_native(&[Slot::Kernel([14; 32])], &seed).expect("another enrolment");
    assert_eq!(
        check_v4(
            &other.root,
            read.slots[1].kind(),
            &read.slots[1].context(),
            &policy.trailers[1],
            true
        ),
        Err(Refused::Path)
    );
}
