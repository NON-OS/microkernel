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

//! The tools gate: a target gets a tools partition only beside the running
//! kernel, with a kept disk named, on a backend the in-use record has a
//! code for, and on no backend of the kept disk.

use nonos_disk::{tools_gate, ToolsFacts, ToolsRefusal};

const NVME: u8 = 3;
const USB_MSC: u8 = 4;

/// A kernel file signed with a proof, as the image build lays one out.
fn signed(kernel: &[u8]) -> Vec<u8> {
    let mut f = kernel.to_vec();
    f.extend_from_slice(&[0x5E; 64 + 32]);
    let total = (f.len() + 64) as u64;
    f.extend_from_slice(b"NONOSIMG");
    f.extend_from_slice(&[1, 0, 1, 0, 1, 1, 0, 0]);
    f.extend_from_slice(&total.to_le_bytes());
    let k = kernel.len() as u32;
    for v in [0, k, k, 64, k + 64, 32, 1, 0, 1, 0] {
        f.extend_from_slice(&v.to_le_bytes());
    }
    f
}

fn facts(file: &[u8], kept: Option<u8>, target: Option<u8>) -> ToolsFacts<'_> {
    let measured = Ok(*blake3::hash(&file[..1024]).as_bytes());
    ToolsFacts { measured, kernel_file: file, kept_backend: kept, target_backend: target }
}

fn file() -> Vec<u8> {
    signed(&[0x7F; 1024])
}

#[test]
fn a_target_off_the_kept_backend_beside_the_running_kernel_is_given_one() {
    let f = file();
    assert_eq!(tools_gate(&facts(&f, Some(USB_MSC), Some(NVME))), Ok(()));
}

#[test]
fn a_kernel_that_failed_to_say_its_measurement_gives_none() {
    let f = file();
    let failed = ToolsFacts { measured: Err(-14), ..facts(&f, Some(USB_MSC), Some(NVME)) };
    assert_eq!(tools_gate(&failed), Err(ToolsRefusal::Unmeasured(-14)));
}

#[test]
fn another_kernel_gives_none() {
    let mut f = file();
    let running = facts(&f, Some(USB_MSC), Some(NVME)).measured;
    f[7] ^= 1;
    let other = ToolsFacts { measured: running, ..facts(&f, Some(USB_MSC), Some(NVME)) };
    assert_eq!(tools_gate(&other), Err(ToolsRefusal::OtherKernel));
}

#[test]
fn no_kept_disk_named_gives_none() {
    let f = file();
    assert_eq!(tools_gate(&facts(&f, None, Some(NVME))), Err(ToolsRefusal::KeptUnknown));
}

#[test]
fn a_target_the_record_has_no_code_for_gives_none() {
    let f = file();
    assert_eq!(tools_gate(&facts(&f, Some(USB_MSC), None)), Err(ToolsRefusal::TargetUncoded));
}

/// The kernel names instance 0 alone; an installer may count the same disk
/// as another instance, so every disk of the backend is refused.
#[test]
fn every_target_on_the_kept_backend_gives_none() {
    let f = file();
    assert_eq!(tools_gate(&facts(&f, Some(NVME), Some(NVME))), Err(ToolsRefusal::SharesKept));
}
