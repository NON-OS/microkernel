// Where the unwinder finds this program's frame tables. The kernel maps a
// capsule's ELF image whole, its first loaded segment starting at file
// offset 0, so the ELF header and program headers sit at the image's base,
// which the linker names `__ehdr_start`. Linked with --eh-frame-hdr, the
// image has a PT_GNU_EH_FRAME header naming its .eh_frame_hdr, the sorted
// table the unwinder searches by address. Found once at start and handed
// to the unwinder; a program built with panic=abort never compiles this.

use crate::sync::atomic::{AtomicUsize, Ordering};

const PT_LOAD: u32 = 1;
const PT_GNU_EH_FRAME: u32 = 0x6474_e550;
const PHDR_SIZE: usize = 56;
// More than any image the linker writes; a header claiming more is not one.
const MAX_PHDRS: usize = 64;

unsafe extern "C" {
    // Defined by lld when the ELF header lies in a loaded segment.
    static __ehdr_start: u8;
}

static EH_FRAME_HDR: AtomicUsize = AtomicUsize::new(0);

struct Finder;
static FINDER: Finder = Finder;

// SAFETY: `find` only reports the address `locate` read from this image's
// own program headers, which stays mapped for the life of the process.
unsafe impl unwind::EhFrameFinder for Finder {
    fn find(&self, _pc: usize) -> Option<unwind::FrameInfo> {
        let hdr = EH_FRAME_HDR.load(Ordering::Relaxed);
        (hdr != 0).then(|| unwind::FrameInfo {
            text_base: None,
            kind: unwind::FrameInfoKind::EhFrameHdr(hdr),
        })
    }
}

/// Find the table and give the unwinder its finder. Without one a panic
/// cannot unwind: it aborts, after its message is printed, as under panic=abort.
pub fn init() {
    if let Some(hdr) = locate() {
        EH_FRAME_HDR.store(hdr, Ordering::Relaxed);
        let _ = unwind::set_custom_eh_frame_finder(&FINDER);
    }
}

fn locate() -> Option<usize> {
    // SAFETY: `__ehdr_start` is the first byte of this image's ELF header, mapped
    // with the image; it is read only once the magic and class say it is 64-bit
    // ELF, and every program header read lies inside the count and size it gives.
    unsafe {
        let base: *const u8 = &raw const __ehdr_start;
        let at = |off: usize| base.wrapping_add(off);
        let ident = core::slice::from_raw_parts(base, 5);
        if ident != b"\x7fELF\x02" {
            return None;
        }
        let phoff = at(32).cast::<u64>().read_unaligned() as usize;
        let phentsize = at(54).cast::<u16>().read_unaligned() as usize;
        let phnum = at(56).cast::<u16>().read_unaligned() as usize;
        if phentsize != PHDR_SIZE || phnum == 0 || phnum > MAX_PHDRS {
            return None;
        }
        let phdr = |i: usize| {
            let p = at(phoff + i * PHDR_SIZE);
            let kind = p.cast::<u32>().read_unaligned();
            let offset = p.wrapping_add(8).cast::<u64>().read_unaligned() as usize;
            let vaddr = p.wrapping_add(16).cast::<u64>().read_unaligned() as usize;
            (kind, offset, vaddr)
        };
        // The load bias: where the segment at file offset 0 went, less its link address.
        let first = (0..phnum).map(phdr).find(|&(k, off, _)| k == PT_LOAD && off == 0)?;
        let bias = base.addr().checked_sub(first.2)?;
        let (_, _, eh) = (0..phnum).map(phdr).find(|&(k, _, _)| k == PT_GNU_EH_FRAME)?;
        bias.checked_add(eh)
    }
}
