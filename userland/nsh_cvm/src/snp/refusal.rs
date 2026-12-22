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

//! Every refusal of an SEV-SNP report, in the order the checks run
//! (docs/nsh/nsh-v1-cvm.md, "SEV-SNP: what the client checks").

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SnpRefusal {
    /// The report is not 1184 bytes of a version read, or a signature
    /// half has its top 24 bytes set.
    Format,
    /// SIGNATURE_ALGO is not ECDSA P-384 with SHA-384.
    Algorithm,
    /// The endorsement key certificate does not parse, or the time of the
    /// check is outside its validity period.
    Cert,
    /// It is signed by no pinned ASK or ASVK of a generation the policy
    /// accepts.
    Chain,
    /// The report says one kind of key signed it and the certificate is
    /// the other, or the report names a kind that does not exist.
    KeyKind,
    /// No revocation list of the generation, signed by its pinned ARK,
    /// covers the time of the check.
    Revocation,
    /// A current list of the generation revokes the pinned ASK or ASVK, or
    /// the endorsement key certificate.
    Revoked,
    /// The certificate key is not P-384.
    KeyType,
    /// The report signature does not verify under the certificate.
    Signature,
    /// The VCEK hwID is not the report chip id.
    ChipId,
    /// The certificate TCB is not the report REPORTED_TCB, or the
    /// report sets a reserved TCB byte.
    TcbMismatch,
    /// REPORTED_TCB is below the policy minimum in some component.
    TcbLow,
    /// The guest policy allows debugging, migration, or lacks bit 17.
    GuestPolicy,
    /// The report was asked for at a VMPL other than the one the policy names.
    Vmpl,
    /// REPORT_DATA is not the one this handshake asks for.
    ReportData,
    /// MEASUREMENT is the launch digest of no accepted release.
    Measurement,
    /// GUEST_SVN is below the policy minimum.
    GuestSvn,
}

impl SnpRefusal {
    /// The name the client shows, `POLICY (snp-<name>)`.
    pub fn name(self) -> &'static str {
        match self {
            SnpRefusal::Format => "snp-format",
            SnpRefusal::Algorithm => "snp-algorithm",
            SnpRefusal::Cert => "snp-cert",
            SnpRefusal::Chain => "snp-chain",
            SnpRefusal::KeyKind => "snp-key-kind",
            SnpRefusal::Revocation => "snp-revocation",
            SnpRefusal::Revoked => "snp-revoked",
            SnpRefusal::KeyType => "snp-key-type",
            SnpRefusal::Signature => "snp-signature",
            SnpRefusal::ChipId => "snp-chip-id",
            SnpRefusal::TcbMismatch => "snp-tcb-mismatch",
            SnpRefusal::TcbLow => "snp-tcb-low",
            SnpRefusal::GuestPolicy => "snp-guest-policy",
            SnpRefusal::Vmpl => "snp-vmpl",
            SnpRefusal::ReportData => "snp-report-data",
            SnpRefusal::Measurement => "snp-measurement",
            SnpRefusal::GuestSvn => "snp-guest-svn",
        }
    }
}
