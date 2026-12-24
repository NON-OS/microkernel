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

//! What each line means: what was checked, against what, what it leaves
//! open, and how to settle it on another machine. The same on every boot but
//! for whose keys signed the kernel: a page points at a published release
//! only when the keys are those of one.

use super::facts::Keys;
use super::step::Item;

pub struct Guide {
    pub checked: &'static str,
    pub against: &'static str,
    /// What a pass here does not say.
    pub limits: &'static str,
    pub elsewhere: &'static str,
    /// What to type there, when a tool settles it.
    pub command: Option<&'static str>,
}

/// The label on the board and the title of the page.
pub const fn title(item: Item) -> &'static str {
    match item {
        Item::Loader => "Loader",
        Item::Signature => "Kernel signature",
        Item::Rollback => "Rollback",
        Item::Proof => "STARK proof",
        Item::Kernel => "Kernel",
        Item::Programs => "Programs",
        Item::Document => "TPM document",
        Item::Route => "Network route",
        Item::Memory => "Device memory",
        Item::Kept => "What is kept",
        Item::Authority => "Who holds authority",
    }
}

/// `release` when the keys are those of a release, `other` when they are
/// development keys or nobody named them.
const fn by(keys: Keys, release: &'static str, other: &'static str) -> &'static str {
    match keys {
        Keys::Release => release,
        Keys::Unsaid | Keys::Development => other,
    }
}

/// The key the loader checked the kernel with.
const fn loader_key(keys: Keys) -> &'static str {
    match keys {
        Keys::Development => "The key built into the loader. It is a development key.",
        Keys::Unsaid | Keys::Release => "The key built into the loader.",
    }
}

/// Where another copy of a program and its trailer comes from.
pub const fn program_elsewhere(keys: Keys) -> &'static str {
    by(
        keys,
        "With this program and its trailer from the release:",
        "With this program and its trailer from the build of this image:",
    )
}

/// What the code is, and what to hold it against.
pub const fn code_words(keys: Keys) -> &'static str {
    by(
        keys,
        "The measurements of the kernel and the loader, and the roots they were checked \
         against. Read it with a phone and compare it with the values the release publishes.",
        "The measurements of the kernel and the loader, and the roots they were checked \
         against. Read it with a phone and compare it with the build of this image.",
    )
}

pub const fn guide(item: Item, keys: Keys) -> Guide {
    match item {
        Item::Loader => Guide {
            checked: "The kernel read the log the TPM keeps of what started before it, replayed \
                      it to the values the TPM holds, and looked up the loader it names.",
            against: "The boot root the loader handed over. Its signature was checked with the key built \
                      into the kernel.",
            limits: "A match does not show that this loader started the kernel. It does not cover the \
                     firmware of the machine, which runs first.",
            elsewhere: by(keys, "With the loader file and its trailer from the release:", "With the loader file and its trailer from the build of this image:"),
            command: Some("nonos-proof-verify bootloader --root ROOT --image LOADER.efi TRAILER"),
        },
        Item::Signature => Guide {
            checked: "The loader checked the signature over the whole kernel image before it \
                      gave the machine to it.",
            against: loader_key(keys),
            limits: "A signature says whose key signed the kernel. It does not say that the \
                     kernel is free of faults. The record keeps the result and not the signature scheme.",
            elsewhere: by(
                keys,
                "Hold the kernel measurement on the Kernel page against the one published with \
                 the release.",
                "Hold the kernel measurement on the Kernel page against the hash of the kernel \
                 file in the build of this image.",
            ),
            command: None,
        },
        Item::Rollback => Guide {
            checked: "The loader compares the index of the kernel with the lowest this machine may \
                      start. Without a TPM or a store it has nothing to compare with, and it says \
                      so on its screen.",
            against:
                "A counter in the TPM, and a mark beside the store on a machine that keeps one.",
            limits: "It does not show whether a newer kernel exists. The result is what the \
                     loader handed over.",
            elsewhere: "Restart and compare it with the line Rollback on the screen of the loader.",
            command: None,
        },
        Item::Proof => Guide {
            checked: "The loader verified a STARK proof that the measurement of this kernel is in \
                      the signed tree of kernels.",
            against: "The kernel tree root built into the loader.",
            limits: "It proves which kernel runs. It does not prove that the kernel behaves, and \
                     it says nothing about a root the loader did not hold.",
            elsewhere: by(keys, "With the kernel image and its trailer from the release:", "With the kernel image and its trailer from the build of this image:"),
            command: Some("nonos-proof-verify kernel --root ROOT --image KERNEL TRAILER"),
        },
        Item::Kernel => Guide {
            checked: "The loader hashed the kernel image it started. The signature and the STARK \
                      proof are both about that hash.",
            against: by(
                keys,
                "The kernel published with the release.",
                "The key and the kernel tree root built into the loader.",
            ),
            limits: "The value was taken before the kernel ran. It does not watch the kernel \
                     after that.",
            elsewhere: by(keys, "Hash the kernel image of the release and compare all 64 digits:", "Hash the kernel image of the build and compare all 64 digits:"),
            command: Some("b3sum KERNEL"),
        },
        Item::Programs => Guide {
            checked: "The kernel measures each program before it runs and checks a path from that \
                      measurement and its capabilities to a signed root.",
            against: "The root of the signed tree the kernel carries.",
            limits: "No STARK proof covers a program: the kernel checks a hash path. It shows \
                     which program runs, not that the program behaves.",
            elsewhere: by(keys, "With the program and its trailer from the release:", "With the program and its trailer from the build of this image:"),
            command: Some(
                "nonos-proof-verify capsule --root ROOT --image PROGRAM --caps CAPS TRAILER",
            ),
        },
        Item::Document => Guide {
            checked: "This window sent the TPM a random challenge and checked the answer: the \
                      signature, the challenge, the registers and the list of programs.",
            against: "The key the TPM itself reported.",
            limits: "This window cannot know that the key sits in a real TPM, and a machine \
                     cannot be the only judge of itself. Another machine settles both.",
            elsewhere: "Connect to this machine with nsh from one that has enrolled it. It asks \
                        its own challenge and checks the same document:",
            command: Some("nsh --connect ADDRESS:PORT --host NAME"),
        },
        Item::Route => Guide {
            checked: "Which route is the default, and what its transport last reported about itself.",
            against: "The directory keys built into the transport.",
            limits: "It covers the default route only. A program may be set to another, and what a \
                     program sends is not checked. A site you sign in to knows who you are.",
            elsewhere: "Open a page that shows the address it sees. It must not be the address of \
                        this network.",
            command: None,
        },
        Item::Memory => Guide {
            checked: "Whether a unit in the machine keeps each device to the memory it was given.",
            against: "The state of that unit as the kernel set it.",
            limits: "It does not cover what a device does with the memory it may reach.",
            elsewhere: "The document of the TPM carries the same facts. nsh refuses a machine \
                        that is open here.",
            command: None,
        },
        Item::Kept => Guide {
            checked: "Nothing was measured. The kernel answers whether this boot keeps the store.",
            against: "The choice made when this machine started.",
            limits: "It does not cover copies you made yourself on another disk.",
            elsewhere: "Start again and look: what was not kept is not there.",
            command: None,
        },
        Item::Authority => Guide {
            checked: "This window read the capabilities of every running program from the kernel \
                      and held them against four rules.",
            against: "The four rules below, the same on every image.",
            limits: "It is the state of this moment. A program that starts later is not in it.",
            elsewhere: by(keys, "In the Terminal, or in the published capability list of the release:", "In the Terminal, or in the capability list of the build:"),
            command: Some("caps"),
        },
    }
}
