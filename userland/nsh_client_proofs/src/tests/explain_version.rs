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

//! What `nsh` says of a document at a version the checker does not read:
//! it names the version `nsh_attest` reads, whatever version was sent.

use nsh_attest::consts::DOC_VERSION;
use nsh_client::connect::explain::refusal;
use nsh_client::{attest_refusal, HostRefusal, Refusal};

#[test]
fn a_refused_version_names_the_version_the_checker_reads() {
    for sent in [3, 4, 5, DOC_VERSION + 1] {
        let a = attest_refusal(nsh_attest::Refusal::Version(sent));
        let said = refusal(&Refusal::Host(HostRefusal::Attest(a)));
        let named = format!("its attestation document is not NONOSATT version {DOC_VERSION}");
        assert!(said.ends_with(&named), "{said}");
    }
}
