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

//! Release roots: enrolled by the person on the consent strip
//! (workbench::ask, Widening::Enrol), each admitting one app at slot 0 with
//! the caps folded there, and removed by the person from Settings.

use nonos_attest_path::{capsule_context, root_of_v5, slot_of, Kind};

use super::release_record::record;
use super::release_rule::{may_enrol, Pin, Refusal, APP_SLOT, RELEASE_EPOCH};
use super::table::TABLE;
use super::Authority;
use crate::security::attest_registry::registry_complete;
use crate::security::capsule_attest::{Admitted, MeasuredImage};
use crate::security::local_build::rules::LOCAL_CEILING;
use crate::security::workbench::consent::Consent;

/// Why a release root was not enrolled, or a kept list not restored.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReleaseError {
    Rule(Refusal),
    /// The attestation registry lost a capsule: no authority is added.
    RegistryIncomplete,
    /// The kept list failed its check and none of it was loaded.
    Refused,
    /// A list was already restored this boot.
    Again,
    /// The TPM could not derive the key a kept list is checked with.
    KeyFailed,
}

/// The slot `trailer` opens and the root it folds to, for the app measured
/// as `digest` holding `caps`, under the pinned epoch. The root is computed
/// from the trailer and these alone; nothing a caller names is compared.
pub fn fold(digest: &[u8; 32], caps: u64, trailer: &[u8]) -> (Option<u8>, Option<[u8; 32]>) {
    let ctx = capsule_context(digest, caps, RELEASE_EPOCH);
    (slot_of(trailer), root_of_v5(Kind::Capsule, &ctx, trailer))
}

/// The root of the release `trailer` names at the app slot, or None when
/// it opens another slot or does not fold.
fn release_root(digest: &[u8; 32], caps: u64, trailer: &[u8]) -> Option<[u8; 32]> {
    match fold(digest, caps, trailer) {
        (Some(APP_SLOT), root) => root,
        _ => None,
    }
}

/// The verdict over `image` of the enrolled release root `trailer` folds to
/// at the app slot, holding `caps`, and the caps pinned there. None when it
/// opens another slot, does not fold, or folds to no release root: one
/// answer for each, so the start form tells none of them apart.
pub fn release_for(
    image: &MeasuredImage<'_>,
    caps: u64,
    trailer: &[u8],
) -> Option<(Admitted, u64)> {
    let root = release_root(image.digest(), caps, trailer)?;
    let (slot, pinned) = TABLE.lock().pinned(&root).map(|(slot, pin)| (slot, pin.caps))?;
    Some((Admitted::of(image, Authority::Developer(slot)), pinned))
}

/// Whether the vendor or this machine owns `root`, which no release takes.
fn reserved(root: &[u8; 32]) -> bool {
    crate::security::capsule_attest::vendor_root().as_ref() == Some(root)
        || crate::security::local_build::root().as_ref() == Some(root)
}

/// Whether the person may be asked to enrol `root`, opened at `slot` with
/// `caps`: checked before anything is shown.
pub fn check_release(slot: Option<u8>, caps: u64, root: &[u8; 32]) -> Result<(), ReleaseError> {
    if caps & !LOCAL_CEILING != 0 {
        return Err(ReleaseError::Rule(Refusal::BeyondCeiling));
    }
    if !registry_complete() {
        return Err(ReleaseError::RegistryIncomplete);
    }
    let reserved = reserved(root);
    let table = TABLE.lock();
    let taken = reserved || table.find(root).is_some();
    may_enrol(slot, caps, LOCAL_CEILING, root, taken, table.release_full())
        .map_err(ReleaseError::Rule)
}

/// Enrol `root` pinned to `pin`, once the person approved exactly these on
/// the strip: `Consent` is made nowhere else (workbench::consent).
pub fn enrol_release(root: [u8; 32], pin: Pin, _approved: Consent) -> Result<u8, ReleaseError> {
    check_release(Some(APP_SLOT), pin.caps, &root)?;
    let slot = TABLE.lock().insert_pinned(root, pin).map_err(ReleaseError::Rule)?;
    crate::security::admission_cache::forget_all();
    Ok(slot)
}

/// Remove the release root `root` for the person, in Settings; its pin, or
/// None when no release holds it. A whole root is never removed here.
pub fn remove_release(root: &[u8; 32], asker: u32) -> Option<Pin> {
    let pin = TABLE.lock().remove_pinned(root)?;
    crate::security::admission_cache::forget_all();
    record(pin.app(), pin.release, root, pin.caps, "removed", Some(asker));
    Some(pin)
}
