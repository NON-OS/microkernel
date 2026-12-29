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

//! The raw stage padded to `__image_end`, the carry header, then the
//! kernel (nonos-apple-stage1/src/carry.rs). The kernel is admitted as the
//! stage admits it before it is appended (stage.rs): its signatures
//! (`kernel_check::signed`), then the floor and its self-attestation under
//! the enrolled root (`admitted::admit`). The whole object is then read back
//! as the stage reads it before it is returned.

use crate::admitted::{self, NotAdmitted};
use crate::carry::{self, CarryError, HEADER_LEN, MAGIC};
use crate::kernel_check::{self, Anchors, Refused};
use crate::kernel_load::Unplaceable;
use crate::public_key::ed25519_id;
use crate::self_attest_check::attests_under;
use nonos_mldsa65::PUBLIC_LEN;

/// The keys, kernel attestation root and rollback floor the stage was
/// built with.
pub struct Trust {
    pub ed25519: [u8; 32],
    pub mldsa65: Box<[u8; PUBLIC_LEN]>,
    pub attest_root: [u8; 32],
    pub floor: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The raw stage is longer than its own `__image_end`.
    StageLongerThanImage,
    /// The object ends before the carry header does.
    NoHeader,
    /// No carry header where the stage looks.
    NoKernel,
    /// The length of the header is refused, or runs past the object.
    Carry(CarryError),
    /// Bytes follow the carried kernel and its evidence.
    TrailingBytes,
    /// The signature check of the stage refuses the kernel.
    Kernel(Refused),
    /// The stage floor or self-attestation check refuses the kernel.
    NotAdmitted(NotAdmitted),
    /// The stage cannot place the kernel.
    Unplaceable(Unplaceable),
    /// The kernel and the stage outgrow the execute window.
    PastWindow,
}

/// What the stage would find carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Carried {
    pub len: u64,
    pub rollback_index: u32,
    pub evidence: crate::carry_evidence::Evidence,
}

fn admit(kernel: &[u8], trust: &Trust) -> Result<u32, Refusal> {
    let id = ed25519_id(&trust.ed25519);
    let anchors = Anchors { ed25519: &trust.ed25519, ed25519_id: &id, mldsa65: &trust.mldsa65 };
    let signed = kernel_check::signed(kernel, &anchors).map_err(Refusal::Kernel)?;
    let index = signed.rollback_index;
    let attests = |k: &[u8], p: &[u8]| attests_under(&trust.attest_root, k, p);
    admitted::admit(signed, trust.floor, attests).map_err(Refusal::NotAdmitted)?;
    Ok(index)
}

/// Read `object` as the stage does: the header at `image_end`, the kernel
/// after it and its evidence, then the kernel signatures, floor and
/// self-attestation.
pub fn check(object: &[u8], image_end: u64, trust: &Trust) -> Result<Carried, Refusal> {
    let at = usize::try_from(image_end).map_err(|_| Refusal::NoHeader)?;
    let header = at
        .checked_add(HEADER_LEN as usize)
        .and_then(|end| object.get(at..end))
        .and_then(|h| <&[u8; HEADER_LEN as usize]>::try_from(h).ok())
        .ok_or(Refusal::NoHeader)?;
    let (start, len) = match carry::find(image_end, header, object.len() as u64) {
        Ok(carry::Carried::Image { at, len }) => (at as usize, len as usize),
        Ok(carry::Carried::Nothing) => return Err(Refusal::NoKernel),
        Err(e) => return Err(Refusal::Carry(e)),
    };
    let evidence = crate::evidence::read(object, start + len)?;
    let rollback_index = admit(&object[start..start + len], trust)?;
    Ok(Carried { len: len as u64, rollback_index, evidence })
}

/// The boot object: `raw` padded to `image_end`, the header, `kernel`.
pub fn compose(
    raw: &[u8],
    image_end: u64,
    kernel: &[u8],
    trust: &Trust,
) -> Result<Vec<u8>, Refusal> {
    let end = usize::try_from(image_end).map_err(|_| Refusal::StageLongerThanImage)?;
    if raw.len() > end {
        return Err(Refusal::StageLongerThanImage);
    }
    if kernel.is_empty() || kernel.len() as u64 > carry::MAX_IMAGE {
        return Err(Refusal::Carry(CarryError::BadLength));
    }
    crate::window_fit::runs(kernel, image_end)?;
    admit(kernel, trust)?;
    let mut object = Vec::with_capacity(end + HEADER_LEN as usize + kernel.len());
    object.extend_from_slice(raw);
    object.resize(end, 0);
    object.extend_from_slice(&MAGIC);
    object.extend_from_slice(&(kernel.len() as u64).to_le_bytes());
    object.extend_from_slice(kernel);
    check(&object, image_end, trust)?;
    Ok(object)
}
