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

//! Taking ownership of this machine's TPM after an install (NKA-2026-006),
//! asked at the console. Until its owner and lockout authorisations are set,
//! any system that can reach the TPM can delete NØNOS's rollback floor; the
//! kernel sets both to values nobody keeps (`MkTpmOwner` SEAL), only for
//! this installer, only on a live boot. The question is asked of the person
//! every time: `--yes`, which names the disk for a script, never answers it.

use std::io::{BufRead, Write};

use nonos_libc::{
    mk_tpm_owner_seal, mk_tpm_owner_state, TPM_FLOOR_PAIR_OURS, TPM_LOCKOUT_AUTH_SET, TPM_OWNER_AUTH_SET,
    TPM_OWNER_CONSENT,
};

/// Whether the TPM can be owned: STATE answers, the floor pair is the
/// loader's, and neither authorisation is set.
fn offered() -> bool {
    let word = mk_tpm_owner_state();
    word >= 0 && {
        let w = word as u64;
        w & TPM_FLOOR_PAIR_OURS != 0 && w & (TPM_OWNER_AUTH_SET | TPM_LOCKOUT_AUTH_SET) == 0
    }
}

/// Ask, and seal only on the typed answer `yes`.
pub fn ask() {
    if !offered() {
        return;
    }
    println!();
    println!("NØNOS will take ownership of this computer's TPM.");
    println!("Another operating system will then need a TPM clear in the firmware settings to use it.");
    println!("A TPM clear will not lower NØNOS's rollback protection: the disk's record restores it.");
    print!("type yes to take ownership, anything else to leave the TPM as it is: ");
    let _ = std::io::stdout().flush();
    let mut typed = String::new();
    if std::io::stdin().lock().read_line(&mut typed).is_err() || typed.trim() != "yes" {
        println!("the TPM was left as it was");
        return;
    }
    match mk_tpm_owner_seal(TPM_OWNER_CONSENT) {
        (0, _) => println!("NØNOS owns this computer's TPM"),
        (errno, done) => eprintln!("install: the TPM was not taken over ({errno}, steps done {done:#x})"),
    }
}
