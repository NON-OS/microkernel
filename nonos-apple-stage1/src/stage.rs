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

//! The work of the booting core, from the boot arguments to the kernel tree
//! and the check of the kernel the stage carries.
//!
//! The MMU is off throughout, so every address the tree and the arguments
//! give is used as it is, and every access to device registers is ordered
//! as written. The outcome of each step is kept in `STAGE1_STATUS`, so a stop is
//! told by the last step reached: on a machine through the framebuffer
//! once there is a console, under QEMU through semihosting (feature
//! "semihosting").

use core::ptr::{addr_of, addr_of_mut, read_volatile, write_volatile};

use crate::admitted::{self, Admitted, NotAdmitted};
use crate::adt::Adt;
use crate::boot_args::{self, BootArgs};
use crate::carry::{self, Carried};
use crate::fbcon::Console;
use crate::kernel_check::{self, Anchors, Refused};
use crate::kernel_load;
use crate::kernel_tree::{self, Plan};
use crate::machine::{self, Machine};
use crate::mmu::{self, ENTRIES, SLOTS};
use crate::start::{self, Write};
use crate::{allocator, heap};
use crate::{cpu, handoff_write};
use crate::{CORES, STACK, STAGE1_CHECKIN, STAGE1_MPIDRS, STAGE1_SPIN, STAGE1_STACKS};

/// Where the stage stopped, and why: the value left in `STAGE1_STATUS`.
#[repr(u64)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    BadBootArgs = 0x10,
    BadAdt = 0x20,
    BadMachine = 0x30,
    /// RAM the identity map cannot describe in whole gigabytes.
    BadMap = 0x35,
    /// No room in the RAM of the payload for the arena.
    NoArena = 0x38,
    TreeTooLarge = 0x40,
    /// Everything up to the tree of the kernel is done, and no kernel is carried.
    NoKernel = 0x50,
    /// A kernel header whose image is empty, too long, or past what iBoot
    /// loaded.
    BadCarry = 0x51,
    /// The image of the kernel is not one the loader reads.
    KernelImage = 0x52,
    /// The kernel is signed by someone the stage does not trust.
    KernelSigner = 0x53,
    /// A signature over the kernel does not hold.
    KernelSignature = 0x54,
    /// The kernel carries no self-attestation proof.
    KernelNoProof = 0x55,
    /// The kernel self-attestation does not hold against the enrolled root.
    KernelAttestation = 0x56,
    /// The admitted kernel is not one the loader places: not a
    /// self-relocating AArch64 ET_DYN linked low with an arm64 Image header,
    /// or its segments are malformed (`kernel_load::Unplaceable`).
    KernelUnplaceable = 0x57,
    /// The kernel was checked, admitted and placed, and is entered next.
    /// Written just before the branch; nothing of the stage runs after it.
    KernelEntering = 0x58,
    /// RAM holds no 2 MiB block for the kernel clear of everything in use.
    NoKernelRoom = 0x59,
    /// iBoot left no `random-seed` in `/chosen`, or a short one, and the
    /// kernel has no other entropy on this machine to start from.
    NoSeed = 0x5A,
    /// The memory map for the kernel could not be written.
    NoHandoffMap = 0x5B,
    /// The signed rollback index of the kernel is below the floor of the stage.
    KernelBelowFloor = 0x5C,
}

#[no_mangle]
static mut STAGE1_STATUS: u64 = 0;
/// Cores started, and cores that checked in.
#[no_mangle]
static mut STAGE1_STARTED: u64 = 0;

/// The tables of the identity map, page aligned as a table base must be.
#[repr(C, align(4096))]
struct Tables {
    l0: [u64; ENTRIES],
    l1: [[u64; ENTRIES]; SLOTS],
}
static mut TABLES: Tables = Tables { l0: [0; ENTRIES], l1: [[0; ENTRIES]; SLOTS] };
/// Where the console draws, so what it drew with caching on can be cleaned.
static mut FB_BASE: u64 = 0;

/// The size of the arena: room for the kernel checks' proof and signature
/// work, many times what they were seen to need at once.
const ARENA: u64 = 64 << 20;
const FDT_LEN: usize = 64 * 1024;
/// The tree of the kernel, on the 8-byte boundary the arm64 boot protocol asks
/// of the tree passed in x0.
#[repr(C, align(8))]
struct Tree([u8; FDT_LEN]);
static mut FDT: Tree = Tree([0; FDT_LEN]);
static mut FDT_STRINGS: [u8; 4096] = [0; 4096];
/// The length of the tree of the kernel once written.
#[no_mangle]
static mut STAGE1_FDT_LEN: u64 = 0;

extern "C" {
    static __image_end: u8;
}

fn dsb() {
    // SAFETY: a barrier; no memory or register is changed.
    unsafe { core::arch::asm!("dsb sy", "sev", options(nostack, preserves_flags)) };
}

fn counter() -> (u64, u64) {
    let (now, freq): (u64, u64);
    // SAFETY: reading the generic counter and its frequency has no effect.
    unsafe {
        core::arch::asm!("isb", "mrs {}, cntpct_el0", out(reg) now, options(nostack, preserves_flags));
        core::arch::asm!("mrs {}, cntfrq_el0", out(reg) freq, options(nostack, preserves_flags));
    }
    (now, freq)
}

fn status(v: u64) {
    // SAFETY: only the booting core writes it, and nothing else runs yet.
    unsafe { write_volatile(addr_of_mut!(STAGE1_STATUS), v) };
    #[cfg(feature = "semihosting")]
    crate::semihosting::report(v);
}

impl Stop {
    fn says(self) -> &'static [u8] {
        match self {
            Stop::BadBootArgs => b"the boot arguments are not ones this stage reads",
            Stop::BadAdt => b"the Apple device tree could not be read",
            Stop::BadMachine => b"the device tree does not describe a machine this stage boots",
            Stop::BadMap => b"RAM is not in whole gigabytes the stage can map",
            Stop::NoArena => b"no room for the stage's arena",
            Stop::TreeTooLarge => b"the kernel's device tree did not fit",
            Stop::NoKernel => b"no kernel is carried; stopped here",
            Stop::BadCarry => b"the carried kernel's header is not one this stage reads",
            Stop::KernelImage => b"the kernel's image is not one the loader reads",
            Stop::KernelSigner => b"the kernel is not signed by the keys this stage trusts",
            Stop::KernelSignature => b"a signature over the kernel does not hold",
            Stop::KernelNoProof => b"the kernel carries no self-attestation",
            Stop::KernelAttestation => b"the kernel's self-attestation does not hold",
            Stop::KernelUnplaceable => b"the kernel is not an image the stage can place",
            Stop::KernelEntering => b"entering the kernel",
            Stop::NoKernelRoom => b"no room in RAM for the kernel clear of what is in use",
            Stop::NoSeed => b"no random-seed in /chosen for the kernel's entropy",
            Stop::NoHandoffMap => b"the kernel's memory map could not be written",
            Stop::KernelBelowFloor => {
                b"the kernel is older than this stage's rollback floor allows"
            }
        }
    }
}

/// The framebuffer iBoot left lit, as a console, when the arguments describe
/// one this stage can draw on.
fn console<'a>(args: &BootArgs) -> Option<Console<'a>> {
    let v = &args.video;
    let (width, height, stride) = (v.width as usize, v.height as usize, v.stride as usize);
    let len = stride.checked_mul(height)? / 4;
    if v.base == 0 || len == 0 {
        return None;
    }
    // SAFETY: iBoot hands the framebuffer over with the boot arguments; it is
    // memory the stage may write, `stride * height` bytes long.
    let fb = unsafe { core::slice::from_raw_parts_mut(v.base as *mut u32, len) };
    let c = Console::new(fb, width, height, stride, v.depth)?;
    // SAFETY: only the booting core writes it.
    unsafe { write_volatile(addr_of_mut!(FB_BASE), v.base) };
    Some(c)
}

/// With caching on, push what the console drew out to the framebuffer.
fn show(con: &Option<Console>) {
    if let Some(c) = con {
        // SAFETY: only the booting core writes it.
        let base = unsafe { read_volatile(addr_of!(FB_BASE)) };
        cpu::clean(base, base + c.drawn_bytes() as u64);
    }
}

fn stop(con: &mut Option<Console>, why: Stop) -> ! {
    if let Some(c) = con {
        c.write(b"\n");
        c.write(why.says());
        c.write(b" (status ");
        c.hex(why as u64);
        c.write(b")\n");
    }
    show(con);
    status(why as u64);
    #[cfg(feature = "semihosting")]
    crate::semihosting::exit(why as u64);
    #[cfg(not(feature = "semihosting"))]
    loop {
        // SAFETY: waiting for an event changes no state.
        unsafe { core::arch::asm!("wfe", options(nostack, preserves_flags)) };
    }
}

/// `len` bytes of physical memory at `at`, MMU off.
///
/// # Safety
/// `[at, at + len)` must be RAM the stage may read for as long as it runs.
unsafe fn phys<'a>(at: u64, len: u64) -> &'a [u8] {
    unsafe { core::slice::from_raw_parts(at as *const u8, len as usize) }
}

pub fn run(args_at: u64, base: u64) -> ! {
    // SAFETY: iBoot hands over the boot arguments at x0 in RAM, and the
    // structure is at least this long whatever its revision.
    let raw = unsafe { phys(args_at, boot_args::HEADER_LEN as u64) };
    let Ok(args) = boot_args::parse(raw) else { stop(&mut None, Stop::BadBootArgs) };
    let mut con = console(&args);
    if let Some(c) = &mut con {
        c.write(b"NONOS first stage for Apple silicon\n\n");
    }
    // SAFETY: `parse` checked the tree lies inside the RAM the arguments
    // describe.
    let tree = unsafe { phys(args.devtree, args.devtree_size) };
    let Ok(adt) = Adt::new(tree) else { stop(&mut con, Stop::BadAdt) };
    let Ok(m) = machine::read(&adt) else { stop(&mut con, Stop::BadMachine) };
    status(1);
    if let Some(c) = &mut con {
        c.write(b"SoC t");
        c.hex(u64::from(m.chip));
        c.write(b", RAM ");
        c.hex(m.dram_base);
        c.write(b" + ");
        c.dec(m.dram_size >> 20);
        c.write(b" MiB, AIC");
        c.dec(u64::from(m.aic.revision));
        c.write(b" at ");
        c.hex(m.aic.base);
        c.write(b", ");
        c.dec(m.cpu_count as u64);
        c.write(b" cores\n");
        crate::survey::say(c, &args, &adt);
    }
    let (started, up) = start_cores(&m, base);
    status(2);
    if let Some(c) = &mut con {
        c.write(b"cores started ");
        c.dec(started);
        c.write(b", checked in ");
        c.dec(up);
        c.write(b"\n");
    }
    // The symbol of the linker for the end of the image, bss included.
    let end = addr_of!(__image_end) as u64;
    // The kernel the stage carries, right after it in what iBoot loaded.
    // SAFETY: iBoot loaded at least the room of the header past the stage when
    // it carries a kernel, and RAM goes on past the stage when it does not.
    let header = unsafe { &*(end as *const [u8; carry::HEADER_LEN as usize]) };
    let carried = match carry::find(end, header, args.top_of_kernel_data) {
        Ok(c) => c,
        Err(_) => stop(&mut con, Stop::BadCarry),
    };
    // What the stage keeps reading: itself, then the image of the kernel.
    let kept_end = match carried {
        Carried::Image { at, len } => at + len,
        Carried::Nothing => end,
    };

    // Caching on, now every other core is parked with the MMU off: the work
    // from here runs from Normal memory. Built with the MMU off, so the
    // tables are in memory; every range read from now on is invalidated,
    // so no line left by iBoot is hit.
    // SAFETY: only the booting core touches the tables, before they are live.
    let tables = unsafe { &mut *addr_of_mut!(TABLES) };
    let l1_base = addr_of!(tables.l1) as u64;
    let built = mmu::build(m.dram_base, m.dram_size, &mut tables.l0, &mut tables.l1, |i| {
        l1_base + (i * ENTRIES * 8) as u64
    });
    if built.is_err() {
        stop(&mut con, Stop::BadMap);
    }
    cpu::invalidate(base, kept_end);
    cpu::invalidate(args_at, args_at + boot_args::HEADER_LEN as u64);
    cpu::invalidate(args.devtree, args.devtree + args.devtree_size);
    // SAFETY: the tables map RAM, which holds the stage, its stack, the
    // kernel it carries, the boot arguments and the tree, one to one, and
    // every one of those ranges was just invalidated.
    unsafe {
        cpu::on(addr_of!(tables.l0) as u64, mmu::tcr(cpu::e2h(), cpu::pa_range()), mmu::MAIR)
    };
    status(3);
    // The arena the kernel checks allocate from, above what iBoot placed
    // and clear of everything the stage still reads or draws on.
    let fb = (args.video.base, args.video.stride.saturating_mul(args.video.height));
    let avoid = [
        (base, kept_end - base),
        (args_at, boot_args::HEADER_LEN as u64),
        (args.devtree, args.devtree_size),
        fb,
    ];
    let ram_end = args.phys_base.saturating_add(args.mem_size);
    // Room for the checks' work and for the stage copy of the image,
    // which is the only copy checked and loaded (`copy_in`).
    let carried_len = match carried {
        Carried::Image { len, .. } => len,
        Carried::Nothing => 0,
    };
    let Some(arena_len) = carried_len.checked_add(0x3FFF).map(|l| ARENA + (l & !0x3FFF)) else {
        stop(&mut con, Stop::NoArena)
    };
    let Some(arena) =
        heap::place(args.top_of_kernel_data, arena_len, args.phys_base, ram_end, &avoid)
    else {
        stop(&mut con, Stop::NoArena)
    };
    cpu::invalidate(arena, arena + arena_len);
    // SAFETY: placed inside the RAM the boot arguments give the payload,
    // clear of the stage, its arguments, the tree and the framebuffer, and
    // mapped Normal; invalidated so no line iBoot left is hit; nothing has
    // been allocated before.
    unsafe { allocator::init(arena, arena_len) };
    if let Some(c) = &mut con {
        c.write(b"arena at ");
        c.hex(arena);
        c.write(b", ");
        c.dec(arena_len >> 20);
        c.write(b" MiB\n");
    }
    #[cfg(feature = "semihosting")]
    crate::semihosting::dump(b"stage1-arena.bin\0", &arena.to_le_bytes());
    // A refusal stops inside `admit`; coming back means admitted. What is
    // admitted is the copy of the stage, never the bytes iBoot loaded, so
    // nothing can change between the check and the load.
    let admitted = match carried {
        Carried::Image { at, len } => {
            let copy = copy_in(&mut con, at, len);
            #[cfg(feature = "semihosting")]
            // SAFETY: `find` bounded the carried image inside what iBoot
            // loaded, mapped Normal, and nothing reads it after `copy_in`.
            unsafe {
                scribble(at, len)
            };
            Some(admit(&mut con, copy))
        }
        Carried::Nothing => None,
    };
    let plan = Plan { reserved: (base, end - base), spin_table: addr_of!(STAGE1_SPIN) as u64 };
    // SAFETY: only the booting core touches the buffers of the tree.
    let written = unsafe {
        kernel_tree::write(&m, &plan, &mut (*addr_of_mut!(FDT)).0, &mut *addr_of_mut!(FDT_STRINGS))
    };
    let Ok(len) = written else { stop(&mut con, Stop::TreeTooLarge) };
    if let Some(c) = &mut con {
        c.write(b"kernel device tree written, ");
        c.dec(len as u64);
        c.write(b" bytes\n");
    }
    show(&con);
    // SAFETY: as above.
    unsafe { write_volatile(addr_of_mut!(STAGE1_FDT_LEN), len as u64) };
    #[cfg(feature = "semihosting")]
    // SAFETY: the tree was just written and nothing else touches it.
    crate::semihosting::dump(b"stage1-kernel.dtb\0", unsafe { &(&*addr_of!(FDT)).0[..len] });
    let entry = admitted.map(|kernel: Admitted| {
        let avoid = [
            (base, kept_end - base),
            (args_at, boot_args::HEADER_LEN as u64),
            (args.devtree, args.devtree_size),
            fb,
            (arena, arena_len),
        ];
        let entry = load(
            &mut con,
            kernel.kernel(),
            args.top_of_kernel_data,
            args.phys_base,
            ram_end,
            &avoid,
        );
        let handoff = hand_over(&mut con, &args, &adt, &m, (base, end), args_at, &kernel, entry);
        (entry, handoff)
    });
    // Caching off again before anything that runs with the MMU off reads
    // what was written: the tree, the data of the stage, the screen, and the
    // kernel (cleaned in `load`).
    cpu::clean(base, end);
    show(&con);
    // SAFETY: everything written with caching on was cleaned just above.
    unsafe { cpu::off() };
    status(4);
    let Some((entry, handoff)) = entry else { stop(&mut con, Stop::NoKernel) };
    status(Stop::KernelEntering as u64);
    // SAFETY: the MMU and caches are off; the image of the kernel, its tree and
    // the spin table its secondaries wait on were cleaned to the point of
    // coherency with the MMU on; `entry` is inside the image `load` placed
    // and wrote, the tree is the one written above, and the handoff and its
    // map are in the image of the stage, cleaned with it.
    unsafe { cpu::enter(entry, addr_of!(FDT) as u64, handoff) }
}

/// Write the handoff of the kernel (handoff_write.rs); its address, for x1.
#[allow(clippy::too_many_arguments)]
fn hand_over(
    con: &mut Option<Console>,
    args: &BootArgs,
    adt: &Adt,
    m: &Machine,
    stage: (u64, u64),
    args_at: u64,
    kernel: &Admitted,
    entry: u64,
) -> u64 {
    use crate::ram_map::{LOADER_DATA, RESERVED};
    let v = &args.video;
    let kept = [
        (stage.0, stage.1 - stage.0, LOADER_DATA),
        (args_at, boot_args::HEADER_LEN as u64, LOADER_DATA),
        (args.devtree, args.devtree_size, LOADER_DATA),
        (v.base, v.stride.saturating_mul(v.height), RESERVED),
    ];
    let drawn = con.as_ref().map_or(0, |c| c.drawn_bytes() as u64);
    let facts = handoff_write::Facts {
        entry,
        kernel,
        seed: adt.path("/chosen").and_then(|n| n.prop("random-seed")),
        dram: (m.dram_base, m.dram_size),
        free: (args.top_of_kernel_data, args.phys_base.saturating_add(args.mem_size)),
        kept: &kept,
        video: v,
        drawn_rows: drawn.checked_div(v.stride).unwrap_or(0),
    };
    match handoff_write::write(&facts) {
        Ok(at) => at,
        Err(handoff_write::Refused::NoSeed) => stop(con, Stop::NoSeed),
        Err(handoff_write::Refused::NoMap) => stop(con, Stop::NoHandoffMap),
    }
}

/// The carried image copied into the arena: from here on only the copy is
/// read, so what is checked is what is loaded and entered.
fn copy_in(con: &mut Option<Console>, at: u64, len: u64) -> &'static [u8] {
    let Ok(layout) = core::alloc::Layout::from_size_align(len as usize, 16) else {
        stop(con, Stop::NoArena)
    };
    // SAFETY: `layout` is not zero-sized: `carry::find` refuses an empty
    // image.
    let to = unsafe { alloc::alloc::alloc(layout) };
    if to.is_null() {
        stop(con, Stop::NoArena);
    }
    // SAFETY: `find` bounded `[at, at + len)` inside what iBoot loaded and
    // it is mapped Normal; `to` is `len` fresh bytes of the arena, which
    // `heap::place` put clear of it; the copy is never freed.
    unsafe {
        core::ptr::copy_nonoverlapping(at as *const u8, to, len as usize);
        core::slice::from_raw_parts(to, len as usize)
    }
}

/// Under QEMU only: overwrite the bytes iBoot loaded once they are copied,
/// so a boot that still enters proves the stage checked and loaded its copy
/// and never went back to the original.
///
/// # Safety
/// `[at, at + len)` is the carried image, mapped Normal, read by nothing.
#[cfg(feature = "semihosting")]
unsafe fn scribble(at: u64, len: u64) {
    unsafe { core::ptr::write_bytes(at as *mut u8, 0xA5, len as usize) };
}

/// Place the admitted kernel by the rules of the loader, write its segments and
/// zero what follows their file bytes, and clean it to the point of
/// coherency. Stops when it cannot be placed. Returns the physical entry.
fn load(
    con: &mut Option<Console>,
    kernel: &[u8],
    top: u64,
    ram_base: u64,
    ram_end: u64,
    avoid: &[(u64, u64)],
) -> u64 {
    let Ok(layout) = kernel_load::read(kernel) else { stop(con, Stop::KernelUnplaceable) };
    let Some(placed) = kernel_load::place(&layout, top, ram_base, ram_end, avoid) else {
        stop(con, Stop::NoKernelRoom)
    };
    cpu::invalidate(placed.block, placed.end);
    for (to, from, file, zero) in kernel_load::writes(&layout, &placed) {
        // SAFETY: `read` held each segment file bytes inside `kernel` and
        // `place` put `[load, end)`, which holds every destination, inside
        // RAM and clear of everything the stage still uses; the map is on
        // and the block is RAM, mapped Normal.
        unsafe {
            core::ptr::copy_nonoverlapping(
                kernel.as_ptr().add(from as usize),
                to as *mut u8,
                file as usize,
            );
            core::ptr::write_bytes((to + file) as *mut u8, 0, zero as usize);
        }
    }
    cpu::clean(placed.block, placed.end);
    if let Some(c) = con {
        c.write(b"kernel placed at ");
        c.hex(placed.load);
        c.write(b", entry ");
        c.hex(placed.entry);
        c.write(b"\n");
    }
    show(con);
    #[cfg(feature = "semihosting")]
    crate::semihosting::dump(b"stage1-kernel-placed.bin\0", &{
        let mut out = [0u8; 40];
        for (i, v) in [placed.block, placed.load, placed.entry, placed.end, addr_of!(FDT) as u64]
            .into_iter()
            .enumerate()
        {
            out[8 * i..8 * i + 8].copy_from_slice(&v.to_le_bytes());
        }
        out
    });
    placed.entry
}

/// Check the kernel as the loader does, signatures first, then its
/// self-attestation, and stop at the first refusal. The checks run with
/// caching on: The lock of ML-DSA is an exclusive load and store, which Device
/// memory does not promise to keep.
fn admit<'a>(con: &mut Option<Console>, image: &'a [u8]) -> Admitted<'a> {
    let trust = Anchors {
        ed25519: &crate::trust::NONOS_PUBLIC_KEY,
        ed25519_id: &crate::trust::NONOS_KEY_ID,
        mldsa65: &crate::trust::NONOS_MLDSA65_PUBLIC_KEY,
    };
    if let Some(c) = con {
        c.write(b"kernel carried, ");
        c.dec(image.len() as u64);
        c.write(b" bytes; checking it\n");
    }
    show(con);
    let signed = match kernel_check::signed(image, &trust) {
        Ok(s) => s,
        Err(Refused::Image(_)) => stop(con, Stop::KernelImage),
        Err(Refused::Signer) => stop(con, Stop::KernelSigner),
        Err(Refused::Signature { .. }) => stop(con, Stop::KernelSignature),
    };
    if let Some(c) = con {
        c.write(b"signed by both trusted keys, rollback index ");
        c.dec(u64::from(signed.rollback_index));
        c.write(b" (floor ");
        c.dec(u64::from(crate::floor::ROLLBACK_FLOOR));
        c.write(b"), BLAKE3 ");
        let mut text = [0u8; 16];
        for (i, b) in signed.hash[..8].iter().enumerate() {
            text[2 * i] = b"0123456789abcdef"[usize::from(b >> 4)];
            text[2 * i + 1] = b"0123456789abcdef"[usize::from(b & 0xf)];
        }
        c.write(&text);
        c.write(b"...\n");
    }
    show(con);
    #[cfg(feature = "semihosting")]
    let rollback_index = signed.rollback_index;
    let admitted = match admitted::admit(
        signed,
        crate::floor::ROLLBACK_FLOOR,
        crate::self_attest::verify_kernel_self_attestation,
    ) {
        Ok(a) => a,
        Err(NotAdmitted::NoProof) => stop(con, Stop::KernelNoProof),
        Err(NotAdmitted::Attestation) => stop(con, Stop::KernelAttestation),
        Err(NotAdmitted::BelowFloor { .. }) => stop(con, Stop::KernelBelowFloor),
    };
    if let Some(c) = con {
        c.write(b"self-attestation holds; arena peak ");
        c.dec(crate::allocator::peak() as u64 >> 10);
        c.write(b" KiB, stack ");
        c.dec(stack_used() as u64 >> 10);
        c.write(b" KiB\n");
    }
    #[cfg(feature = "semihosting")]
    crate::semihosting::dump(b"stage1-kernel-check.bin\0", &{
        let mut out = [0u8; 48];
        out[..32].copy_from_slice(admitted.hash());
        out[32..36].copy_from_slice(&rollback_index.to_le_bytes());
        out[36..40].copy_from_slice(&(crate::allocator::peak() as u32).to_le_bytes());
        out[40..44].copy_from_slice(&(stack_used() as u32).to_le_bytes());
        out
    });
    admitted
}

/// How deep the stack of the booting core has reached: it starts zeroed with
/// the rest of `.bss` and grows down, so the lowest byte not zero marks the
/// deepest point. A frame that wrote only zeros there would hide, so this
/// is a floor, not an exact figure.
fn stack_used() -> usize {
    // SAFETY: reading the stack of the booting core, below where it runs.
    let stack = unsafe { &*addr_of!(STAGE1_STACKS[0]) };
    STACK - stack.iter().position(|b| *b != 0).unwrap_or(STACK)
}

/// Fill the core table, then start every core but this one and wait up to
/// 100 ms for each to check in, as m1n1 waits. A core that does not is
/// left; the roster of the kernel counts what came up.
fn start_cores(m: &Machine, base: u64) -> (u64, u64) {
    let cpus = m.cpus[..m.cpu_count].iter().flatten();
    for (i, cpu) in cpus.clone().enumerate().take(CORES) {
        // SAFETY: no secondary runs yet; the table is read only by them.
        unsafe { write_volatile(addr_of_mut!(STAGE1_MPIDRS[i]), cpu.mpidr) };
    }
    dsb();
    let (mut started, mut up) = (0u64, 0u64);
    for (i, cpu) in cpus.enumerate().take(CORES).filter(|(_, c)| !c.boot) {
        // SAFETY: the tree names the implementation registers of the core.
        let rvbar = unsafe { read_volatile(cpu.impl_reg as *const u64) };
        let Ok(writes) = start::writes(m, cpu, base, rvbar) else { continue };
        for w in writes.into_iter().flatten() {
            // SAFETY: `start::writes` named these registers, from the tree,
            // for this core; the MMU is off, so they are device accesses.
            unsafe {
                match w {
                    Write::U64 { at, value } => write_volatile(at as *mut u64, value),
                    Write::U32 { at, value } => write_volatile(at as *mut u32, value),
                }
            }
        }
        started += 1;
        let (begin, freq) = counter();
        loop {
            // SAFETY: the core writes its check-in once, with a dsb.
            if unsafe { read_volatile(addr_of!(STAGE1_CHECKIN[i])) } != 0 {
                up += 1;
                break;
            }
            let (now, _) = counter();
            if now.wrapping_sub(begin) > freq / 10 {
                break;
            }
            core::hint::spin_loop();
        }
    }
    // SAFETY: only the booting core writes it.
    unsafe { write_volatile(addr_of_mut!(STAGE1_STARTED), started << 32 | up) };
    (started, up)
}
