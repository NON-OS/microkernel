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

//! The transmit timestamp of a request, which the reply must echo: drawn from
//! the random number instruction of the CPU, which takes no right, so that the
//! request carries nothing of this machine.

/// Eight random bytes for a request, from `draw`, which gives a random word
/// or None; a word of zero is not used, since a reply with no originate time
/// would echo it. None when `draw` gave nothing usable in `tries` asks.
pub fn nonce(tries: u32, mut draw: impl FnMut() -> Option<u64>) -> Option<[u8; 8]> {
    (0..tries).find_map(|_| draw().filter(|&w| w != 0)).map(u64::to_be_bytes)
}

/// A random word from the CPU, or None on a CPU without the instruction or
/// when it gave none this time.
pub fn cpu_word() -> Option<u64> {
    #[cfg(target_arch = "x86_64")]
    {
        // CPUID leaf 1, ECX bit 30: RDRAND is there.
        let has = core::arch::x86_64::__cpuid(1).ecx & (1 << 30) != 0;
        if has {
            return rdrand();
        }
    }
    None
}

#[cfg(target_arch = "x86_64")]
fn rdrand() -> Option<u64> {
    let mut word = 0u64;
    // SAFETY: called only once CPUID said the CPU has RDRAND.
    let ok = unsafe { rdrand_step(&mut word) };
    (ok == 1).then_some(word)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "rdrand")]
unsafe fn rdrand_step(word: &mut u64) -> i32 {
    core::arch::x86_64::_rdrand64_step(word)
}

/// How many words are asked for before a request goes unsent: RDRAND may
/// give none for a moment while its source refills.
pub const TRIES: u32 = 10;
