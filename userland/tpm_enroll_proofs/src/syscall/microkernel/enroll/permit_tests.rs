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

//! Who may make each `MkEnroll` operation: DeviceSecret every one, Enrol
//! every one but AkSign, a caller with neither none.

use super::request::{permitted, Request};
use crate::security::tpm::enroll::EkKind;

#[test]
fn enrol_admits_every_operation_but_an_ak_signature() {
    let every = [
        Request::EkPublic(EkKind::EccP256),
        Request::EkCertificate(EkKind::Rsa2048),
        Request::AkPublic,
        Request::Activate(EkKind::EccP256, &[1], &[2]),
        Request::AkSign(&[7; 32]),
    ];
    for req in &every {
        let sign = matches!(req, Request::AkSign(_));
        assert!(permitted(true, false, req), "{req:?}");
        assert!(permitted(true, true, req), "{req:?}");
        assert_eq!(permitted(false, true, req), !sign, "{req:?}");
        assert!(!permitted(false, false, req), "{req:?}");
    }
}
