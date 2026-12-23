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

/// Choices the record of the kernel does not carry: the DMA consent, which
/// reaches it as a flag, and the look of the screens, which stays here.
pub const DMA: usize = rec::CHOICES;
pub const LARGE: usize = rec::CHOICES + 1;
pub const CONTRAST: usize = rec::CHOICES + 2;
/// How many places the model holds a value in.
pub const SLOTS: usize = rec::CHOICES + 3;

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

/// A value: its word, and what the machine does while it is chosen.
pub type Value = (&'static [u8], &'static [u8]);

pub struct Line {
    pub kind: Kind,
    /// A stable name, for logs and tests.
    pub key: &'static str,
    pub label: &'static [u8],
    /// What a fact says. Empty for a choice, whose values say it.
    pub help: &'static [u8],
    /// Each value in the order of the numbers kept. Empty for a fact.
    pub values: &'static [Value],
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
    values: &'static [Value],
) -> Line {
    let default = if slot < rec::CHOICES { rec::DEFAULTS.get(slot) } else { 0 };
    Line { kind: Kind::Choice(slot), key, label, help: b"", values, default }
}

const fn fact(f: Fact, key: &'static str, label: &'static [u8], help: &'static [u8]) -> Line {
    Line { kind: Kind::Fact(f), key, label, help, values: &[], default: 0 }
}

const SECURITY: &[Line] = &[
    choice(
        rec::POLICY,
        "security.policy",
        b"Security policy",
        &[
            (b"Standard", b"N\xD8NOS starts when the kernel is signed, attested and current."),
            (
                b"Hardened",
                b"N\xD8NOS also refuses to start without Secure Boot, a TPM and an IOMMU.",
            ),
        ],
    ),
    choice(
        DMA,
        "security.dma",
        b"DMA protection",
        &[
            (b"On", b"Devices reach only memory they are given. With no IOMMU, N\xD8NOS stops."),
            (
                b"Off for one disk and one display",
                b"One disk and one display reach all memory. Only for a machine with no IOMMU.",
            ),
        ],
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
        &[
            (
                b"What you chose in N\xD8NOS",
                b"N\xD8NOS writes to a disk only once you turned keeping on in N\xD8NOS.",
            ),
            (b"Nothing", b"N\xD8NOS refuses every write to a disk and starts no installer until the next start."),
        ],
    ),
    choice(
        rec::USB_DISKS,
        "privacy.usb_disks",
        b"USB disks",
        &[(b"On", b"USB disks can be used."), (b"Off", b"The USB disk driver does not start.")],
    ),
    choice(
        rec::SOUND,
        "privacy.sound",
        b"Sound and microphones",
        &[
            (b"On", b"Sound can be played and recorded."),
            (b"Off", b"No sound driver starts, for playing or for recording."),
        ],
    ),
    choice(
        rec::CAMERA,
        "privacy.camera",
        b"Camera",
        &[(b"On", b"The camera can be used."), (b"Off", b"The camera driver does not start.")],
    ),
    choice(
        rec::BLUETOOTH,
        "privacy.bluetooth",
        b"Bluetooth",
        &[(b"On", b"Bluetooth can be used."), (b"Off", b"The Bluetooth driver does not start.")],
    ),
];

const NETWORK: &[Line] = &[choice(
    rec::NETWORK,
    "network.access",
    b"Network",
    &[
        (b"Off", b"No network driver or service starts, and no program may use a network."),
        (b"Wired only", b"Wired network drivers start. Wi-Fi drivers do not."),
        (b"Wired and Wi-Fi", b"Wired and Wi-Fi network drivers start."),
    ],
)];

const HARDWARE: &[Line] = &[choice(
    rec::CORES,
    "hardware.cores",
    b"Processor cores",
    &[
        (b"All", b"The kernel starts every processor core."),
        (b"1", b"The kernel starts one core. The others stay off."),
        (b"2", b"The kernel starts up to two cores. The others stay off."),
        (b"4", b"The kernel starts up to four cores. The others stay off."),
        (b"8", b"The kernel starts up to eight cores. The others stay off."),
    ],
)];

const DISPLAY: &[Line] = &[
    choice(
        rec::MODE,
        "display.mode",
        b"Resolution",
        &[
            (b"Native", b"The resolution the display starts with."),
            (b"1920 \xD7 1080", b"1920 by 1080 pixels, from the start screens on."),
            (b"1280 \xD7 720", b"1280 by 720 pixels, from the start screens on."),
            (b"1024 \xD7 768", b"1024 by 768 pixels, from the start screens on."),
            (b"800 \xD7 600", b"800 by 600 pixels, from the start screens on."),
        ],
    ),
    choice(
        LARGE,
        "display.large_text",
        b"Large text",
        &[
            (b"Off", b"The start screens use text of normal size."),
            (b"On", b"The start screens use larger text."),
        ],
    ),
    choice(
        CONTRAST,
        "display.contrast",
        b"High contrast",
        &[
            (b"Off", b"The start screens show their pictures."),
            (b"On", b"The start screens stand on plain black, with no pictures."),
        ],
    ),
];

const BOOT: &[Line] = &[
    choice(
        rec::ENTRY,
        "boot.entry",
        b"Starts by itself",
        &[
            (b"Standard", b"Standard starts when no key is pressed."),
            (b"Safe Mode", b"Safe Mode starts when no key is pressed: no network and no sound."),
            (b"Air-Gapped", b"Air-Gapped starts when no key is pressed: no network."),
            (
                b"Recovery",
                b"Recovery starts when no key is pressed: a terminal and files, no network.",
            ),
        ],
    ),
    choice(
        rec::START,
        "boot.menu",
        b"Boot menu",
        &[
            (
                b"When a key is pressed",
                b"The menu opens on a key. From a disk that is not internal, it always opens.",
            ),
            (b"Always", b"The menu opens on every start."),
        ],
    ),
    choice(
        rec::WAIT,
        "boot.wait",
        b"Menu waits",
        &[
            (b"3 s", b"The menu waits 3 seconds for a key."),
            (b"5 s", b"The menu waits 5 seconds for a key."),
            (b"10 s", b"The menu waits 10 seconds for a key."),
            (b"30 s", b"The menu waits 30 seconds for a key."),
        ],
    ),
];

const DIAGNOSTICS: &[Line] = &[
    choice(
        rec::SERIAL,
        "diagnostics.serial",
        b"Kernel serial log",
        &[
            (b"On", b"The kernel writes its log to the serial port."),
            (
                b"Off",
                b"The serial port gets only an error the kernel stops on, and a confirmation code.",
            ),
        ],
    ),
    fact(
        Fact::SecureBoot,
        "diagnostics.secure_boot",
        b"Secure Boot",
        b"Whether the firmware starts only signed loaders.",
    ),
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
