// NØNOS Operating System
// Copyright (C) 2026 NØNOS Contributors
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

use nonos_boot::boot::prepare::HandoffParams;
use nonos_boot::boot::BootAttestationResult;
use nonos_boot::handoff::types::{AttestPolicy, InstallHandoff};
use nonos_boot::kernel_verify::CryptoVerifyResult;
use nonos_boot::security::SecurityContext;

pub fn handoff_params(
    security: &SecurityContext,
    crypto: &CryptoVerifyResult,
    attestation: BootAttestationResult,
    policy: AttestPolicy,
    install: InstallHandoff,
) -> HandoffParams {
    HandoffParams {
        signature_valid: crypto.signature_valid,
        secure_boot: security.secure_boot_enabled,
        kernel_hash: crypto.kernel_hash_full,
        attestation,
        policy,
        tpm_measured: security.measured_boot_active,
        install,
    }
}
