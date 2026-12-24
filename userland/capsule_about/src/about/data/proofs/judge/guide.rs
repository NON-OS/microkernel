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
//! open, and how to settle it on another machine. The same on every boot;
//! the values beside it are not.

use super::step::Item;

pub struct Guide {
    /// The label on the board and the title of the page.
    pub title: &'static str,
    pub checked: &'static str,
    pub against: &'static str,
    /// What a pass here does not say.
    pub limits: &'static str,
    pub elsewhere: &'static str,
    /// What to type there, when a tool settles it.
    pub command: Option<&'static str>,
}

pub const fn guide(item: Item) -> Guide {
    match item {
        Item::Loader => Guide {
            title: "Loader",
            checked: "The kernel read the log the TPM keeps of what started before it, replayed \
                      it to the values the TPM holds, and looked up the loader it names.",
            against: "The boot root the loader handed over. Its signature was checked with the key built \
                      into the kernel.",
            limits: "A match does not show that this loader started the kernel. It does not cover the \
                     firmware of the machine, which runs first.",
            elsewhere: "With the loader file and its trailer from the release:",
            command: Some("nonos-proof-verify bootloader --root ROOT --image LOADER.efi TRAILER"),
        },
        Item::Signature => Guide {
            title: "Kernel signature",
            checked: "The loader checked the signature over the whole kernel image before it \
                      gave the machine to it.",
            against: "The key built into the loader.",
            limits: "A signature says who released the kernel. It does not say that the kernel \
                     is free of faults. The record keeps the result and not the signature scheme.",
            elsewhere: "Hold the kernel measurement on the Kernel page against the one published \
                        with the release.",
            command: None,
        },
        Item::Rollback => Guide {
            title: "Rollback",
            checked: "The loader compares the release with the oldest one this machine may \
                      start. Without a TPM or a store it has nothing to compare with, and it says \
                      so on its screen.",
            against:
                "A counter in the TPM, and a mark beside the store on a machine that keeps one.",
            limits: "It does not show whether this is the newest release. The result is what the \
                     loader handed over.",
            elsewhere: "Restart and compare it with the line Rollback on the screen of the loader.",
            command: None,
        },
        Item::Proof => Guide {
            title: "STARK proof",
            checked: "The loader verified a STARK proof that the measurement of this kernel is in \
                      the tree of kernels the release enrolled.",
            against: "The kernel tree root built into the loader.",
            limits: "It proves which kernel runs. It does not prove that the kernel behaves, and \
                     it says nothing about a root the loader did not hold.",
            elsewhere: "With the kernel image and its trailer from the release:",
            command: Some("nonos-proof-verify kernel --root ROOT --image KERNEL TRAILER"),
        },
        Item::Kernel => Guide {
            title: "Kernel",
            checked: "The loader hashed the kernel image it started. The signature and the STARK \
                      proof are both about that hash.",
            against: "The kernel published with the release.",
            limits: "The value was taken before the kernel ran. It does not watch the kernel \
                     after that.",
            elsewhere: "Hash the kernel image of the release and compare all 64 digits:",
            command: Some("b3sum KERNEL"),
        },
        Item::Programs => Guide {
            title: "Programs",
            checked: "The kernel measures each program before it runs and checks a path from that \
                      measurement and its capabilities to a signed root.",
            against: "The root of the release tree the kernel carries.",
            limits: "No STARK proof covers a program: the kernel checks a hash path. It shows \
                     which program runs, not that the program behaves.",
            elsewhere: "With the program and its trailer from the release:",
            command: Some(
                "nonos-proof-verify capsule --root ROOT --image PROGRAM --caps CAPS TRAILER",
            ),
        },
        Item::Document => Guide {
            title: "TPM document",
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
            title: "Network route",
            checked: "Which route is the default, and what its transport last reported about itself.",
            against: "The directory keys built into the transport.",
            limits: "It covers the default route only. A program may be set to another, and what a \
                     program sends is not checked. A site you sign in to knows who you are.",
            elsewhere: "Open a page that shows the address it sees. It must not be the address of \
                        this network.",
            command: None,
        },
        Item::Memory => Guide {
            title: "Device memory",
            checked: "Whether a unit in the machine keeps each device to the memory it was given.",
            against: "The state of that unit as the kernel set it.",
            limits: "It does not cover what a device does with the memory it may reach.",
            elsewhere: "The document of the TPM carries the same facts. nsh refuses a machine \
                        that is open here.",
            command: None,
        },
        Item::Kept => Guide {
            title: "What is kept",
            checked: "Nothing was measured. The kernel answers whether this boot keeps the store.",
            against: "The choice made when this machine started.",
            limits: "It does not cover copies you made yourself on another disk.",
            elsewhere: "Start again and look: what was not kept is not there.",
            command: None,
        },
        Item::Authority => Guide {
            title: "Who holds authority",
            checked: "This window read the capabilities of every running program from the kernel \
                      and held them against four rules.",
            against: "The four rules below, the same on every image.",
            limits: "It is the state of this moment. A program that starts later is not in it.",
            elsewhere: "In the Terminal, or in the published capability list of the release:",
            command: Some("caps"),
        },
    }
}
