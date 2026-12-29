// NONOS Operating System (AGPL-3.0-or-later)
//! The boot handoff of the kernel, written once the kernel is placed and passed
//! in x1: the panel iBoot lit, a memory map that keeps the pages of the stage,
//! iBoot memory and the framebuffer out of the kernel free RAM
//! (ram_map.rs), the kernel digest, and an entropy seed. The M5 has no
//! RNDR, so the seed is the one iBoot leaves in `/chosen` for XNU, hashed
//! into the record, flagged as those of the firmware, and wiped where iBoot left
//! it. Both statics are in the image of the stage, which the kernel tree
//! reserves and the map keeps as Loader Data.

use core::mem::{size_of, MaybeUninit};
use core::ptr::{addr_of, addr_of_mut};

#[path = "handoff_fb.rs"]
mod handoff_fb;

use crate::admitted::Admitted;
use crate::boot_args::Video;
use crate::handoff::{flags, BootHandoffV1, MemoryMapEntry, Module};
use crate::ram_map::{self, Kept, MAX_RUNS};

static mut HANDOFF: MaybeUninit<BootHandoffV1> = MaybeUninit::zeroed();
static mut MAP: MaybeUninit<[MemoryMapEntry; MAX_RUNS]> = MaybeUninit::zeroed();
static mut MODULES: MaybeUninit<[Module; MAX_MODULES]> = MaybeUninit::zeroed();

/// The trailer, record and measurement of the stage, and the manifest and
/// file of the trackpad firmware.
pub const MAX_MODULES: usize = 5;

/// The fewest seed bytes taken as a seed: the 32 of the record.
pub const MIN_SEED: usize = 32;
const SEED_CONTEXT: &str = "NONOS apple stage1 2026-12 chosen random-seed";

pub enum Refused {
    /// No `random-seed` in `/chosen`, or one shorter than MIN_SEED.
    NoSeed,
    /// The memory map could not be written (ram_map::build).
    NoMap,
}

pub struct Facts<'a> {
    pub entry: u64,
    /// The kernel both checks admitted, the only thing that sets
    /// `kernel_sig_ok`.
    pub kernel: &'a Admitted<'a>,
    pub seed: Option<&'a [u8]>,
    pub dram: (u64, u64),
    pub free: (u64, u64),
    pub kept: &'a [Kept],
    pub video: &'a Video,
    /// Pixel rows the console of the stage has drawn.
    pub drawn_rows: u64,
    /// What the stage hands the kernel beside itself, at most MAX_MODULES.
    pub modules: &'a [Module],
    /// Milliseconds since 1970, 0 when no clock was read.
    pub unix_ms: u64,
}

/// Write the handoff and its map; the address of the handoff, for x1.
pub fn write(f: &Facts) -> Result<u64, Refused> {
    let seed = f.seed.filter(|s| s.len() >= MIN_SEED).ok_or(Refused::NoSeed)?;
    let map = ram_map::build(f.dram, f.free, f.kept).ok_or(Refused::NoMap)?;
    let mut h =
        BootHandoffV1 { entry_point: f.entry, flags: flags::RNG_FIRMWARE, ..Default::default() };
    h.timing.unix_epoch_ms = f.unix_ms;
    h.rng.seed32 = blake3::derive_key(SEED_CONTEXT, seed);
    if let Some(fb) = handoff_fb::framebuffer(f.video, f.drawn_rows) {
        h.fb = fb;
        h.flags |= flags::FB_AVAILABLE;
    }
    h.meas.kernel_blake3 = *f.kernel.hash();
    h.meas.kernel_sig_ok = 1;
    // SAFETY: only the booting core runs this, once, and nothing else
    // touches these statics; an all-zero entry is a valid one (plain
    // integers), which is what the zeroed static holds.
    let (entries, handoff, mods) = unsafe {
        let mods = (*addr_of_mut!(MODULES)).assume_init_mut();
        ((*addr_of_mut!(MAP)).assume_init_mut(), &mut *addr_of_mut!(HANDOFF), mods)
    };
    let count = f.modules.len().min(MAX_MODULES);
    mods[..count].copy_from_slice(&f.modules[..count]);
    h.modules.ptr = addr_of!(MODULES) as u64;
    h.modules.count = count as u32;
    for (e, r) in entries.iter_mut().zip(map.runs()) {
        e.memory_type = r.kind;
        e.physical_start = r.start;
        e.page_count = r.pages();
        e.attribute = r.attribute();
    }
    h.mmap.ptr = addr_of!(MAP) as u64;
    h.mmap.entry_size = size_of::<MemoryMapEntry>() as u32;
    h.mmap.entry_count = map.runs().len() as u32;
    h.mmap.desc_version = 1;
    handoff.write(h);
    let (at, len) = (seed.as_ptr() as u64, seed.len());
    // SAFETY: `at` is the bytes of the seed in the tree iBoot left, RAM mapped
    // Normal one to one, and nothing reads them after the hash above.
    unsafe { core::ptr::write_bytes(at as *mut u8, 0, len) };
    crate::cpu::clean(at, at + len as u64);
    #[cfg(feature = "semihosting")]
    // SAFETY: the statics were written above and are read only here.
    unsafe {
        let bytes = |p: u64, n: usize| core::slice::from_raw_parts(p as *const u8, n);
        let n = size_of::<MemoryMapEntry>() * map.runs().len();
        crate::semihosting::dump(
            b"stage1-handoff.bin\0",
            bytes(addr_of!(HANDOFF) as u64, size_of::<BootHandoffV1>()),
        );
        crate::semihosting::dump(b"stage1-handoff-map.bin\0", bytes(addr_of!(MAP) as u64, n));
        let m = size_of::<Module>() * count;
        crate::semihosting::dump(
            b"stage1-handoff-modules.bin\0",
            bytes(addr_of!(MODULES) as u64, m),
        );
    }
    Ok(addr_of!(HANDOFF) as u64)
}
