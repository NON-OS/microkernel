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

//! What the kernel of the fixed machine holds about its boot. A test sets one
//! scene on its own thread; without one the boot passed every check and there
//! is no TPM.

use std::cell::RefCell;

use crate::attest::{AttestPolicy, AttestStatus, PolicyTree, ZK_STARK};
use crate::boot_attest::{AdmittedLoader, BootAttest};
use crate::boot_facts::{FloorKeeper, KeyClass, RollbackRecord};

/// What the service of a name answers to a request, `None` for silence.
pub type Answer = fn(&str, &[u8]) -> Option<Vec<u8>>;

/// Pid, name, capability mask, and who admitted it (`None`: nobody).
pub type Proc = (u32, &'static str, u64, Option<u8>);

#[derive(Clone)]
pub struct Scene {
    pub status: Option<AttestStatus>,
    pub policy: Option<AttestPolicy>,
    pub loader: Option<BootAttest>,
    pub rollback: Option<RollbackRecord>,
    /// Empty for the processes of the fixed machine.
    pub procs: Vec<Proc>,
    /// The document for a challenge, or the errno the call ends with.
    pub document: Result<fn(&[u8; 32]) -> Vec<u8>, i64>,
    pub boot_flags: u32,
    pub keeps: bool,
    /// The rows that are threads, each with the process that leads it.
    pub threads: &'static [(u32, u32)],
    /// Whether the kernel answers the small calls.
    pub answers: bool,
    /// Whether a worker can be started; it runs whole when it is.
    pub workers: bool,
    pub answer: Answer,
    /// The kernel's and the loader's proof trailers this kernel serves.
    pub trailers: [Option<&'static [u8]>; 2],
}

/// Thirty-two bytes that look like a hash and are the same on every run.
pub fn digest(seed: u32) -> [u8; 32] {
    let mut x = seed.wrapping_mul(0x9E37_79B9) | 1;
    core::array::from_fn(|_| {
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        (x >> 11) as u8
    })
}

pub fn admitted_loader() -> AdmittedLoader {
    AdmittedLoader { measurement: digest(1), root: digest(2), epoch: 1 }
}

impl Default for Scene {
    fn default() -> Self {
        let tree = |seed, depth| Some(PolicyTree { root: digest(seed), epoch: 1, depth });
        Scene {
            status: Some(AttestStatus {
                zk_verified: ZK_STARK,
                kernel_sig_ok: 1,
                secure_boot: 1,
                zk_attestation_ok: 1,
                kernel_blake3: digest(3),
                program_hash: digest(4),
            }),
            policy: Some(AttestPolicy { kernel: tree(5, 5), capsule: tree(6, 8) }),
            loader: Some(BootAttest::Measured(admitted_loader())),
            rollback: Some(RollbackRecord::Checked {
                keeper: FloorKeeper::Disk,
                index: 1,
                floor: 1,
                keys: KeyClass::Release,
            }),
            procs: Vec::new(),
            document: Err(-1),
            boot_flags: 0,
            keeps: false,
            threads: &[],
            answers: true,
            workers: false,
            answer: |_, _| None,
            trailers: [None, None],
        }
    }
}

thread_local! {
    static SCENE: RefCell<Scene> = RefCell::new(Scene::default());
}

pub fn set(scene: Scene) {
    SCENE.with(|s| *s.borrow_mut() = scene);
}

pub(crate) fn get<T>(read: impl FnOnce(&Scene) -> T) -> T {
    SCENE.with(|s| read(&s.borrow()))
}
