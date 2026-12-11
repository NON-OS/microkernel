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

//! Capabilities in the words a person reads them in, each the kernel bits
//! it stands for (abi/caps.toml). One phrase is one grant a person can
//! understand: showing a window takes the four graphics bits together, and
//! running takes execution and memory, which no app runs without.

/// Capability bits, as abi/caps.toml numbers them.
const CORE_EXEC: u64 = 1 << 0;
const NETWORK: u64 = 1 << 2;
const IPC: u64 = 1 << 3;
const MEMORY: u64 = 1 << 4;
const FILE_SYSTEM: u64 = 1 << 6;
const DEBUG: u64 = 1 << 8;
const GRAPHICS: u64 = 0xF << 11;
const ENTROPY: u64 = 1 << 29;
const INPUT_CONSUMER: u64 = 1 << 36;
const USER_FILES: u64 = 1 << 40;
const PROCESS_SPAWN: u64 = 1 << 44;

/// Every phrase a manifest may use, and the bits it stands for.
pub const WORDS: &[(&str, u64)] = &[
    ("run", CORE_EXEC | MEMORY),
    ("talk to system services", IPC),
    ("keep its own files", FILE_SYSTEM),
    ("open files you choose", USER_FILES),
    ("use the network", NETWORK),
    ("show a window", GRAPHICS),
    ("read the keyboard and mouse", INPUT_CONSUMER),
    ("draw random numbers", ENTROPY),
    ("start programs", PROCESS_SPAWN),
    ("write to the debug console", DEBUG),
];

/// The bits `phrase` stands for, or None for a phrase the table lacks.
pub fn bits_of(phrase: &str) -> Option<u64> {
    WORDS.iter().find(|(w, _)| *w == phrase).map(|(_, b)| *b)
}

/// The phrase that stands for exactly `bits`, for showing a grant back.
pub fn word_of(bits: u64) -> Option<&'static str> {
    WORDS.iter().find(|(_, b)| *b == bits).map(|(w, _)| *w)
}
