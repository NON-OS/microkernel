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
use super::handoff_params::handoff_params;
use super::install_source::install_source;
use nonos_boot::boot::{
    attest_kernel, commit_rollback, enforce_policy, measure_kernel, run_crypto_verification,
    run_elf_parse, run_handoff_prepare, run_kernel_load,
};
use nonos_boot::crypto::keys::KERNEL_KEY_IS_RELEASE;
use nonos_boot::handoff::types::{rollback_module, RollbackRecord};
use nonos_boot::menu::{BootIntent, SecurityMode};
use nonos_boot::security::SecurityContext;
use nonos_boot::setup;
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
    let mut attestation = attest_kernel(&mut st, &crypto_result);
    let mut kernel_image = run_elf_parse(&mut st, &kernel_data, &crypto_result, gop);
    if let Some((chosen, asked)) = super::late::late_choice(&mut st, gop, &security) {
        if chosen != mode {
            kernel_data = run_kernel_load(&mut st, gop);
            crypto_result = run_crypto_verification(&mut st, &kernel_data, gop, chosen).0;
            attestation = attest_kernel(&mut st, &crypto_result);
            kernel_image = run_elf_parse(&mut st, &kernel_data, &crypto_result, gop);
        }
        (mode, intent) = (chosen, asked);
    }
    let chosen = setup::choose(&mut st, &security, &crypto_result, mode, intent);
    /* The same bytes under the stricter rules. */
    if chosen.hardened && mode != SecurityMode::Hardened {
        enforce_policy(&security, &mut st, gop, SecurityMode::Hardened);
        crypto_result =
            run_crypto_verification(&mut st, &kernel_data, gop, SecurityMode::Hardened).0;
        attestation = attest_kernel(&mut st, &crypto_result);
        kernel_image = run_elf_parse(&mut st, &kernel_data, &crypto_result, gop);
    }
    /* Nothing below picks a kernel: this is the one that starts. */
    if security.measured_boot_active {
        measure_kernel(&mut st, &crypto_result);
    }
    setup::measure(&mut st, &chosen);
    let floor_mode = if chosen.hardened { SecurityMode::Hardened } else { mode };
    if mode == SecurityMode::Standard {
        mode = floor_mode;
    }
    let accepted = commit_rollback(&mut st, &kernel_data, floor_mode, gop);
    nonos_boot::boot_entry::place_own_entry(&mut st);
    let evidence = boot_evidence(&st);
    let mut install = install_source(&st, &kernel_data, intent, evidence.modules());
    super::room::hold_or_stop(&mut st);
    install.profile = mode.handoff_flag();
    install.rollback = rollback_module(accepted.map(|index| {
        let (held, scheme) = (crypto_result.held, crypto_result.scheme);
        RollbackRecord::new(index, held, scheme, KERNEL_KEY_IS_RELEASE)
    }));
    install.setup = chosen.module();
    install.dma_consent = chosen.dma;
    install.floor_approval = super::floor_approval::floor_approval_module(&st);
    let policy = super::approval::with_approval(&st, crypto_result.attest_policy());
    super::proofs::show(&crypto_result, &security, &evidence);
    let params = handoff_params(&security, &crypto_result, attestation, policy, install);
    run_handoff_prepare(st, &kernel_image, params, gop);
}
