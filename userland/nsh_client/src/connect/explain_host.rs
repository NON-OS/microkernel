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

//! The host half of `explain`: why a host was refused before the user's
//! credential left this machine.

use super::explain_attest::attest;
use crate::{EnrolRefusal, HostRefusal};
use alloc::borrow::Cow;

pub(super) fn host(h: &HostRefusal) -> Cow<'static, str> {
    Cow::from(match h {
        HostRefusal::HostSig(_) => {
            "its signature over the handshake does not verify, so it \
                                    does not hold the host keys it presented"
        }
        HostRefusal::Attest(a) => return attest(a),
        HostRefusal::Challenge => {
            "its attestation answers another challenge than this \
                                   handshake's, so it may be replayed"
        }
        HostRefusal::Enrol(e) => enrol(e),
        HostRefusal::FirmwarePcrs => {
            "PCRs 0, 1, 2 and 7 are not the ones it was enrolled with: \
                                      its firmware or boot settings changed; enrol it again"
        }
    })
}

fn enrol(e: &EnrolRefusal) -> &'static str {
    match e {
        EnrolRefusal::Authority => "its enrolment names no authority given with --authority",
        EnrolRefusal::Sig(_) => "its enrolment's authority signature does not verify",
        EnrolRefusal::Fleet => "it is enrolled in another fleet than --fleet",
        EnrolRefusal::Ak => {
            "its enrolment names another TPM attestation key than its quote's: \
                             the machine or its TPM changed; enrol it again"
        }
        EnrolRefusal::HostKeys => "its enrolment names other host keys than the ones it presented",
        EnrolRefusal::HostName => "it is enrolled under another name than --host",
        EnrolRefusal::Expired => {
            "its enrolment has expired; check this machine's clock, or \
                                  enrol the host again"
        }
        EnrolRefusal::Revoked => "its enrolment is in a list given with --revoked-enrol",
    }
}
