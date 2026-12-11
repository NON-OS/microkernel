# boot_tables_proofs

Host tests for the aarch64 boot page tables. The builder, the level 1 and
level 2 table pools, the RAM, direct and register maps, the image page
tables, the stack window and the stack bank behind it, the virtual layout,
the walker and `map_page` / `unmap_page` are the files of the kernel, mounted
by `#[path]`. Only the boot info struct (the AIC in it too), the console and
the TLB flush are stand-ins.

Each test is its own binary, since the tables are statics built once:

- `pi4_8gb`: three RAM regions over eight gigabytes, the second top sharing
  a gigabyte with the peripherals, a GICv2 with no redistributors. Every
  2 MiB of RAM is identity and direct mapped as RAM, the image blocks as
  pages with text alone executable, the registers as Device, and nothing
  at physical 0 is taken for a register window.
- `pool_spent`: 256 GiB, more gigabytes than tables. The direct map stops where
  the pool does and reports it, for the allocator to stop there too.
- `map_page`: a page lands in its level 3 table; one inside a 2 MiB block,
  past the level 3 span or outside level the first entry of 0 is refused.
- `ram_past_512g`: RAM at 1 TiB, as the M3 of Apple and later start it, and an
  AIC in place of the GIC. Each half takes a level 1 table past the first
  level 0 entry, RAM there is mapped as RAM and the AIC as Device.
- `cpu_stacks`: the stack of every CPU in the stack window is its slot of the
  the stack bank of the image, not executable, with the upper half of the slot unmapped
  below the next stack.

Run with `RUST_TEST_THREADS=1 cargo test --release --config
profile.release.overflow-checks=true` from this directory.
- `apple_cuts`: RAM at 1 TiB with the M5 CTXR and CTRR bounds named
  (`nonos,mmu-cuts`). Each 2 MiB block a bound falls inside is pages in
  both halves, mapped as RAM; the blocks beside them stay blocks.
