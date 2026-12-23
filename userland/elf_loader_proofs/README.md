# elf_loader_proofs

Host tests for the kernel ELF loader passes over a mapped image and for the
stores it makes into the address space of a capsule. The kernel files are mounted
by `#[path]`:

- `src/memory/asid_store/*`: stores into an address space that is not
  running, translated and bounded one 4 KiB page at a time.
- `src/elf/loader/core/relocate.rs`: the RELATIVE relocation pass.
- `src/elf/loader/core/rela_table.rs`: where that pass finds its table in the file.
- `src/elf/loader/core/entry.rs`: the checked entry address.
- `src/elf/loader/core/relro.rs`: the PT_GNU_RELRO walk.
- `src/elf/loader/core/map_image.rs` and `load_segment/*`: mapping the
  PT_LOADs, refused when two of them share a page.
- `src/elf/loader/core/writable.rs`, `writable_ranges.rs`, `parse_header/*`,
  `src/elf/{errors,types}`, the address types, page permissions and the
  x86_64 descriptor flags.

Paging, the directmap and SMP are replaced by `src/phys/mod.rs`. Its frames are
consecutive host memory and are named by their host address. The directmap
therefore starts at zero, and frame `i + 1` physically follows frame `i`, as
it does with the kernel next-fit allocator
(src/memory/phys/allocator/alloc.rs:42-50). A store that leaves its frame
shows up in the next one.

- `relocate_tests.rs`: NKA-2026-020. A RELATIVE entry at page end - 4, and
  every other offset that straddles a page, leaves the frame after the data
  frame untouched and refuses the image. The frame after the data frame
  stands for the page table populate_page allocates there. A misaligned entry
  and an entry on a read-only page are refused as well.
- `rela_table_tests.rs`: a relocation table whose PT_LOAD puts it near 2^64,
  past the end of the file or across it refuses the image (`DynamicSectionError`);
  it once overflowed the sums of the pass, an abort in the kernel, or was skipped.
  `verification/host_mutants/elf-relocate.json` removes each half of the check.
- `bounds_tests.rs`: NKA-2026-021. An `e_entry` that overflows the base is an
  error, never a panic, and `e_entry` must lie inside an executable PT_LOAD.
  RELRO outside the image, past its segment, wrapping, or repeated is refused
  before any page is touched.
- `map_image_tests.rs`: PT_LOADs that share a page. The mapper replaces a
  present leaf without freeing its frame, so the second segment orphaned the
  the frame of first one; `map_image` refuses such an image before mapping
  anything, and segments on pages of their own are all mapped.
- `store_tests.rs`: `asid_store` on its own, for every offset and length up
  to two pages.

Run with `cargo test`. The relocation pass is also fuzzed on any bytes ([fuzz](fuzz/README.md)).
