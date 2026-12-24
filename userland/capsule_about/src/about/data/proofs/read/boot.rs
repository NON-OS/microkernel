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

//! What the kernel holds about how it was started.

use nonos_libc::boot_attest::{boot_attest, AdmittedLoader, BootAttest};
use nonos_libc::boot_facts::{boot_facts, FloorKeeper, KeyClass, RollbackRecord};
use nonos_libc::{attest_status_into, mk_attest_policy, AttestStatus, PolicyTree};

use super::super::judge::facts::{Keeper, Keys, Loader, Record, Rollback, Tree, Trees};

pub(super) fn loader() -> Option<Loader> {
    let under = |a: &AdmittedLoader| Tree { root: a.root, epoch: a.epoch };
    Some(match boot_attest()? {
        BootAttest::Measured(a) => Loader::Measured { measurement: a.measurement, tree: under(&a) },
        BootAttest::SelfReported(a) => {
            Loader::SelfReported { measurement: a.measurement, tree: under(&a) }
        }
        BootAttest::Refused(code) => Loader::Refused(code),
        BootAttest::NoEvidence => Loader::NoEvidence,
        BootAttest::NotYet => Loader::NotYet,
    })
}

pub(super) fn record() -> Option<Record> {
    let mut a = AttestStatus::default();
    if attest_status_into(&mut a) != 0 {
        return None;
    }
    Some(Record {
        proof: a.zk_verified,
        signature: a.kernel_sig_ok,
        attested: a.zk_attestation_ok,
        secure_boot: a.secure_boot,
        kernel: a.kernel_blake3,
    })
}

pub(super) fn rollback() -> Option<Rollback> {
    Some(match boot_facts()? {
        RollbackRecord::Absent | RollbackRecord::Refused => Rollback::Unsaid,
        RollbackRecord::Checked { keeper, index, floor, keys } => {
            let keeper = match keeper {
                FloorKeeper::Nobody => Keeper::Nobody,
                FloorKeeper::Disk => Keeper::Disk,
                FloorKeeper::Tpm => Keeper::Tpm,
            };
            let keys = match keys {
                KeyClass::Unsaid => Keys::Unsaid,
                KeyClass::Release => Keys::Release,
                KeyClass::Development => Keys::Development,
            };
            Rollback::Checked { keeper, index, floor, keys }
        }
    })
}

pub(super) fn trees() -> Option<Trees> {
    let tree = |t: PolicyTree| Tree { root: t.root, epoch: t.epoch };
    mk_attest_policy().map(|p| Trees { kernel: p.kernel.map(tree), capsule: p.capsule.map(tree) })
}
