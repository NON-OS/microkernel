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
//! When a boot takes the no-IOMMU posture. Pure, and proven on the host
//! (kernel_proofs::confine_posture).
//!
//! Many machines leave the firmware VT-d or AMD-Vi switch off. With no
//! remapping unit in service a device reaches all of memory whatever the
//! kernel does. Such a boot stops on the refusal card, whatever its profile,
//! naming the reason and the red "No DMA protection" entry of the boot menu
//! (no_iommu_refusal.rs). That entry is the person consent: the loader keeps
//! it in a boot-service-only firmware variable and hands it over as
//! DMA_CONSENT, so nothing a running system does can grant it
//! (NKA-2026-030). With it, a build that carries the posture lets only the
//! allowlist go unconfined: one storage controller to read its own disk and
//! one display controller to show anything, one slot each
//! (unconfined_rule.rs); every other bus-master claim is refused, with its
//! reason. A Hardened, Air-Gapped or AgentProof boot never takes the
//! posture, and a build without the feature has no way to.

/// Why no unit is in service, as the posture line names it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Reason {
    /// Firmware described no remapping hardware at all.
    NoTable,
    /// Firmware described a unit and none came into service.
    UnitDown,
}

impl Reason {
    pub(crate) const fn name(self) -> &'static [u8] {
        match self {
            Self::NoTable => b"no-remapping-hardware-described",
            Self::UnitDown => b"unit-not-in-service",
        }
    }
}

/// Whether this boot takes the posture: built in, no unit in service, a boot
/// that does not refuse it, and the person consent. Taken, it is the
/// allowlist and nothing wider.
pub(crate) const fn enters(
    built: bool,
    unit_in_service: bool,
    refusing_boot: bool,
    consent: bool,
) -> bool {
    built && !unit_in_service && !refusing_boot && consent
}

/// Whether a boot that no profile refuses stops for want of the posture: no
/// unit in service and no posture taken. It stops on the card that names the
/// consent, rather than going on to a machine whose every bus-master claim
/// is refused.
pub(crate) const fn wants_consent(
    built: bool,
    unit_in_service: bool,
    refusing_boot: bool,
    consent: bool,
) -> bool {
    !unit_in_service && !refusing_boot && !(built && consent)
}

/// The boot menu postures that refuse it: Hardened and Air-Gapped promise
/// more than a machine with no IOMMU can give, so their claims stay refused.
pub(crate) const fn refusing_boot(hardened: bool, air_gapped: bool) -> bool {
    hardened || air_gapped
}

/// The reason, from whether firmware described any remapping hardware.
pub(crate) const fn reason(described: bool) -> Reason {
    if described {
        Reason::UnitDown
    } else {
        Reason::NoTable
    }
}
