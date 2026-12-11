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

//! Global RNG seeding: `seed_rng` reseeds from hardware entropy, jitter

use super::super::csprng::ChaChaRng;
use super::super::entropy::{
    collect_seed_entropy_secure, get_tsc_entropy, mark_bootloader_entropy_provided,
};
use super::super::error::{RngError, RngResult};
use super::init::{ensure_initialized, entropy_error_to_rng_error};
use super::mix::mix;
use super::state::{
    GLOBAL_RNG, GLOBAL_STATE, STATE_INITIALIZED, STATE_INITIALIZING, STATE_UNINITIALIZED,
};
use crate::crypto::util::constant_time::{compiler_fence, memory_fence};
use core::ptr;
use core::sync::atomic::Ordering;

/// Reseed from the entropy of the kernel, four counter reads and the stack
/// address, mixed (mix.rs).
pub fn seed_rng() -> RngResult<()> {
    ensure_initialized()?;
    let mut hw_seed = collect_seed_entropy_secure().map_err(entropy_error_to_rng_error)?;
    let mut ticks = jitter();
    let stack = crate::arch::stack_pointer().to_le_bytes();
    let mut key = mix(&[&hw_seed, &ticks, &stack]);
    {
        let mut guard = GLOBAL_RNG.lock();
        if let Some(ref mut rng) = *guard {
            rng.reseed(key);
        }
    }
    erase(&mut [&mut key, &mut hw_seed, &mut ticks]);
    Ok(())
}

/// Seed from the handoff seed of the loader, mixed with the entropy of the kernel
/// (or, when that is refused, counter jitter), the wall clock and the
/// kernel time.
pub fn seed_from_bootloader(bootloader_entropy: &[u8; 32]) -> RngResult<()> {
    mark_bootloader_entropy_provided();
    let mut local = collect_seed_entropy_secure().unwrap_or_else(|_| jitter());
    let rtc = crate::arch::wall_clock::unix_timestamp().unwrap_or(0).to_le_bytes();
    let ms = crate::time::timestamp_millis().to_le_bytes();
    let key = mix(&[bootloader_entropy, &local, &rtc, &ms]);
    erase(&mut [&mut local]);
    install(key)
}

/// Seed from the loader seed and counter jitter alone, for a boot that
/// cannot yet gather the entropy of the kernel.
pub fn seed_direct(bootloader_entropy: &[u8; 32]) -> RngResult<()> {
    mark_bootloader_entropy_provided();
    let mut ticks = jitter();
    let key = mix(&[bootloader_entropy, &ticks]);
    erase(&mut [&mut ticks]);
    install(key)
}

/// Four counter reads, each after a spin of a length the last read picks.
fn jitter() -> [u8; 32] {
    let mut out = [0u8; 32];
    for i in 0..4 {
        let t = get_tsc_entropy();
        out[i * 8..i * 8 + 8].copy_from_slice(&t.to_le_bytes());
        for _ in 0..((t & 0xF) + 1 + 11 * i as u64) {
            core::hint::spin_loop();
        }
    }
    out
}

/// Create the generator keyed with `key`, or reseed the one that exists;
/// `key` is wiped either way.
fn install(mut key: [u8; 32]) -> RngResult<()> {
    let result = match GLOBAL_STATE.compare_exchange(
        STATE_UNINITIALIZED,
        STATE_INITIALIZING,
        Ordering::AcqRel,
        Ordering::Acquire,
    ) {
        Ok(_) => {
            *GLOBAL_RNG.lock() = Some(ChaChaRng::new(key));
            GLOBAL_STATE.store(STATE_INITIALIZED, Ordering::Release);
            Ok(())
        }
        Err(STATE_INITIALIZING) | Err(STATE_INITIALIZED) => {
            while GLOBAL_STATE.load(Ordering::Acquire) == STATE_INITIALIZING {
                core::hint::spin_loop();
            }
            if let Some(ref mut rng) = *GLOBAL_RNG.lock() {
                rng.reseed(key);
            }
            Ok(())
        }
        Err(_) => Err(RngError::NotInitialized),
    };
    erase(&mut [&mut key]);
    result
}

fn erase(buffers: &mut [&mut [u8; 32]]) {
    for buffer in buffers.iter_mut() {
        for b in buffer.iter_mut() {
            // SAFETY: `b` is a live, exclusively borrowed byte.
            unsafe { ptr::write_volatile(b, 0) };
        }
    }
    compiler_fence();
    memory_fence();
}
