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

//! Why the attestation document of a host was refused. The version it names
//! is the one `nsh_attest` reads, `DOC_VERSION`.

use crate::AttestRefusal;
use alloc::borrow::Cow;
use alloc::format;
use nsh_attest::consts::DOC_VERSION;

pub(super) fn attest(a: &AttestRefusal) -> Cow<'static, str> {
    match a {
        AttestRefusal::Version => format!("{}{DOC_VERSION}", text(a)).into(),
        _ => text(a).into(),
    }
}

fn text(a: &AttestRefusal) -> &'static str {
    match a {
        AttestRefusal::Parse => "its attestation document does not parse as NONOSATT",
        AttestRefusal::Version => "its attestation document is not NONOSATT version ",
        AttestRefusal::Challenge => {
            "its attestation answers another challenge than this \
                                     handshake's, so it may be replayed"
        }
        AttestRefusal::Quote => "its TPM quote does not verify, or does not cover this handshake",
        AttestRefusal::ReleasePcrs => {
            "PCRs 8 and 9 name no release in the --releases file: it \
                                       booted another build; add that build's release line \
                                       (nsh-probe writes one) only if you trust that build"
        }
        AttestRefusal::Log => "its boot log does not parse as a TCG event log",
        AttestRefusal::Replay => {
            "its boot log does not replay to the PCRs its TPM quoted, so the \
                                  log does not say what booted"
        }
        AttestRefusal::BootApplication => {
            "PCR 4 holds a boot application that is neither the \
                                           release's loader nor one its enrolment lists; enrol \
                                           it again if that boot manager is yours"
        }
        AttestRefusal::Loader => {
            "the release's loader is not among the applications PCR 4 \
                                  holds: it booted another loader than the --releases line names"
        }
        AttestRefusal::PathOnly => {
            "PCR 14 holds capsules admitted on their path alone, as a \
                                    development image's are; a release host's are admitted by \
                                    the vendor's proof"
        }
        AttestRefusal::NotVendor => {
            "PCR 14 holds no capsule, or one admitted by a person's root \
                                     or a local build rather than the vendor's proof"
        }
        AttestRefusal::Dma => "its IOMMU does not confine every device",
        AttestRefusal::Registry => {
            "its capsule registry is incomplete, or its nsh.front or \
                                    network entries are not the ones the --releases line names"
        }
        AttestRefusal::DeviceProof => "its device proof failed",
        AttestRefusal::Unavailable => {
            "this client was built with no attestation checker \
                                       (build it with the nonos feature)"
        }
    }
}
