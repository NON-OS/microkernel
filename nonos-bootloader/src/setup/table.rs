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

//! Every line of kernel setup: its section, its words, its values. One typed
//! table with nothing drawn and nothing read, so what the screens show, what
//! is saved and what the kernel is handed come from the same place.
//!
//! A line is here only when something acts on it; docs/boot/kernel-setup.md
//! names where. A `Fact` is read-only: what the loader found or checked.

use crate::handoff::types::setup as rec;

/// Choices kept outside the setup record, each in the variable it already
/// had: the No DMA protection setting and the look of the screens.
pub const DMA: usize = rec::CHOICES;
pub const LARGE: usize = rec::CHOICES + 1;
pub const CONTRAST: usize = rec::CHOICES + 2;
pub const STILL: usize = rec::CHOICES + 3;
/// How many places the model holds a value in.
pub const SLOTS: usize = rec::CHOICES + 4;

/// What the loader found or checked, shown and never changed here.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fact {
    SelfAttestation,
    RollbackFloor,
    ReleaseKeys,
    SecureBoot,
    Tpm,
    HardwareRng,
    Signature,
    KernelProof,
    KernelRoot,
    SavedSettings,
}

pub const FACTS: usize = 10;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// A choice, held in this slot.
    Choice(usize),
    Fact(Fact),
}

pub struct Line {
    pub kind: Kind,
    /// A stable name, for logs and tests.
    pub key: &'static str,
    pub label: &'static [u8],
    pub help: &'static [u8],
    /// The words of each value, in the order of the numbers kept. Empty for
    /// a fact.
    pub values: &'static [&'static [u8]],
    pub default: u8,
}

pub struct Section {
    pub name: &'static [u8],
    pub lines: &'static [Line],
}

const fn choice(
    slot: usize,
    key: &'static str,
    label: &'static [u8],
    values: &'static [&'static [u8]],
    help: &'static [u8],
) -> Line {
    let default = if slot < rec::CHOICES { rec::DEFAULTS.get(slot) } else { 0 };
    Line { kind: Kind::Choice(slot), key, label, help, values, default }
}

const fn fact(f: Fact, key: &'static str, label: &'static [u8], help: &'static [u8]) -> Line {
    Line { kind: Kind::Fact(f), key, label, help, values: &[], default: 0 }
}

const ON_OFF: &[&[u8]] = &[b"On", b"Off"];
const OFF_ON: &[&[u8]] = &[b"Off", b"On"];

const SECURITY: &[Line] = &[
    choice(
        rec::POLICY,
        "security.policy",
        b"Security policy",
        &[b"Standard", b"Hardened"],
        b"Hardened refuses to start without Secure Boot, a TPM and an IOMMU.",
    ),
    choice(
        DMA,
        "security.dma",
        b"DMA protection",
        &[b"On", b"Off for one disk and one display"],
        b"Off lets one disk and one display reach all memory. Only for a machine with no IOMMU.",
    ),
    fact(
        Fact::SelfAttestation,
        "security.self_attestation",
        b"Kernel self-attestation",
        b"The kernel starts only with a valid proof of its own measurement.",
    ),
    fact(
        Fact::RollbackFloor,
        "security.rollback_floor",
        b"Rollback floor",
        b"An older release than this one does not start.",
    ),
    fact(
        Fact::ReleaseKeys,
        "security.release_keys",
        b"Release keys",
        b"The keys a kernel must be signed with.",
    ),
];

const PRIVACY: &[Line] = &[
    choice(
        rec::STORAGE,
        "privacy.storage",
        b"What is kept",
        &[b"What you chose in N\xD8NOS", b"Nothing"],
        b"Nothing: every write to a disk is refused until the machine restarts.",
    ),
    choice(
        rec::USB_DISKS,
        "privacy.usb_disks",
        b"USB disks",
        ON_OFF,
        b"Off: the USB disk driver does not start.",
    ),
    choice(
        rec::SOUND,
        "privacy.sound",
        b"Sound and microphones",
        ON_OFF,
        b"Off: no sound driver starts, for playing or for recording.",
    ),
    choice(
        rec::CAMERA,
        "privacy.camera",
        b"Camera",
        ON_OFF,
        b"Off: the camera driver does not start.",
    ),
    choice(
        rec::BLUETOOTH,
        "privacy.bluetooth",
        b"Bluetooth",
        ON_OFF,
        b"Off: the Bluetooth driver does not start.",
    ),
];

const NETWORK: &[Line] = &[choice(
    rec::NETWORK,
    "network.access",
    b"Network",
    &[b"Off", b"Wired only", b"Wired and Wi-Fi"],
    b"Off: no network driver or service starts, and no program may use a network.",
)];

const HARDWARE: &[Line] = &[choice(
    rec::CORES,
    "hardware.cores",
    b"Processor cores",
    &[b"All", b"1", b"2", b"4", b"8"],
    b"How many cores the kernel starts. The others stay off.",
)];

const DISPLAY: &[Line] = &[
    choice(
        rec::MODE,
        "display.mode",
        b"Resolution",
        &[b"Native", b"1920 \xD7 1080", b"1280 \xD7 720", b"1024 \xD7 768", b"800 \xD7 600"],
        b"A new resolution goes back by itself after 15 seconds unless you keep it.",
    ),
    choice(
        LARGE,
        "display.large_text",
        b"Large text",
        OFF_ON,
        b"Larger text on the start screens.",
    ),
    choice(
        CONTRAST,
        "display.contrast",
        b"High contrast",
        OFF_ON,
        b"White on black on the start screens.",
    ),
    choice(STILL, "display.still", b"No motion", OFF_ON, b"The start screens do not animate."),
];

const BOOT: &[Line] = &[
    choice(
        rec::ENTRY,
        "boot.entry",
        b"Default entry",
        &[b"Standard", b"Safe Mode", b"Air-Gapped", b"Recovery"],
        b"What starts when no key is pressed.",
    ),
    choice(
        rec::START,
        "boot.menu",
        b"Boot menu",
        &[b"When a key is pressed", b"Always"],
        b"On an internal disk the menu opens on a key. From any other disk it always opens.",
    ),
    choice(
        rec::WAIT,
        "boot.wait",
        b"Menu waits",
        &[b"3 s", b"5 s", b"10 s", b"30 s"],
        b"How long the menu waits for a key.",
    ),
];

const DIAGNOSTICS: &[Line] = &[
    choice(
        rec::SERIAL,
        "diagnostics.serial",
        b"Kernel serial log",
        ON_OFF,
        b"Off: the kernel writes to the serial port only when it stops on an error.",
    ),
    fact(Fact::SecureBoot, "diagnostics.secure_boot", b"Secure Boot", b"Set in the firmware."),
    fact(
        Fact::Tpm,
        "diagnostics.tpm",
        b"TPM 2.0",
        b"Measures what starts, and seals saved settings.",
    ),
    fact(
        Fact::HardwareRng,
        "diagnostics.rng",
        b"Hardware random numbers",
        b"A source of randomness in the processor or the firmware.",
    ),
];

const PROOFS: &[Line] = &[
    fact(
        Fact::Signature,
        "proofs.signature",
        b"Kernel signature",
        b"Both signatures over the kernel in memory.",
    ),
    fact(
        Fact::KernelProof,
        "proofs.kernel",
        b"Kernel proof",
        b"The STARK proof carried with the kernel.",
    ),
    fact(
        Fact::KernelRoot,
        "proofs.root",
        b"Proven under root",
        b"The start of the root the kernel is enrolled under.",
    ),
    fact(
        Fact::SavedSettings,
        "proofs.settings",
        b"Saved settings",
        b"Whether the settings of this machine were taken, and how they are protected.",
    ),
];

pub const SECTIONS: [Section; 8] = [
    Section { name: b"Security", lines: SECURITY },
    Section { name: b"Privacy", lines: PRIVACY },
    Section { name: b"Network", lines: NETWORK },
    Section { name: b"Hardware", lines: HARDWARE },
    Section { name: b"Display", lines: DISPLAY },
    Section { name: b"Boot", lines: BOOT },
    Section { name: b"Diagnostics", lines: DIAGNOSTICS },
    Section { name: b"Proofs", lines: PROOFS },
];

/// The line that holds `slot`.
pub fn line_of(slot: usize) -> Option<&'static Line> {
    SECTIONS.iter().flat_map(|s| s.lines).find(|l| l.kind == Kind::Choice(slot))
}

/// Seconds the menu waits, by the value of `WAIT`.
pub const WAITS_S: [u32; 4] = [3, 5, 10, 30];

/// The resolutions offered after the native one, by the value of `MODE`.
pub const MODES: [(u32, u32); 5] = [(0, 0), (1920, 1080), (1280, 720), (1024, 768), (800, 600)];
