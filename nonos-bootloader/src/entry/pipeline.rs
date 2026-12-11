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

use super::boot_evidence::boot_evidence;
use super::install_source::install_source;
use nonos_boot::boot::prepare::HandoffParams;
use nonos_boot::boot::{
    attest_kernel, commit_rollback, run_crypto_verification, run_elf_parse, run_handoff_prepare,
    run_kernel_load, BootAttestationResult,
};
use nonos_boot::handoff::types::{AttestPolicy, InstallHandoff};
use nonos_boot::kernel_verify::CryptoVerifyResult;
use nonos_boot::menu::{BootIntent, SecurityMode};
use nonos_boot::security::SecurityContext;
use uefi::prelude::*;

pub fn run_verified_boot(
    mut st: SystemTable<Boot>,
    gop: bool,
    security: SecurityContext,
    mut mode: SecurityMode,
    mut intent: BootIntent,
) -> ! {
    let mut kernel_data = run_kernel_load(&mut st, gop);
    let (mut crypto_result, _) = run_crypto_verification(&mut st, &kernel_data, gop, mode);
    let mut attestation =
        attest_kernel(&mut st, &crypto_result, gop, security.measured_boot_active);
    let mut kernel_image = run_elf_parse(&mut st, &kernel_data, &crypto_result, gop);
    if let Some((chosen, asked)) = super::late::late_choice(&mut st, gop, &security) {
        if chosen != mode {
            kernel_data = run_kernel_load(&mut st, gop);
            crypto_result = run_crypto_verification(&mut st, &kernel_data, gop, chosen).0;
            attestation =
                attest_kernel(&mut st, &crypto_result, gop, security.measured_boot_active);
            kernel_image = run_elf_parse(&mut st, &kernel_data, &crypto_result, gop);
        }
        (mode, intent) = (chosen, asked);
    }
    let accepted = commit_rollback(&mut st, &kernel_data, mode, gop);
    nonos_boot::boot_entry::place_own_entry(&mut st);
    let evidence = boot_evidence(&st);
    let mut install = install_source(&st, &kernel_data, intent, evidence.modules());
    install.profile = mode.handoff_flag();
    install.rollback = nonos_boot::handoff::types::rollback_module(accepted);
    install.floor_approval = super::floor_approval::floor_approval_module(&st);
    let policy = super::approval::with_approval(&st, crypto_result.attest_policy());
    super::proofs::show(&st, gop, &crypto_result, &security, &evidence);
    let params = handoff_params(&security, &crypto_result, attestation, policy, install);
    run_handoff_prepare(st, &kernel_image, params, gop);
}

fn handoff_params(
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
