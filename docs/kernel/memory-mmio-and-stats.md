# Kernel MMIO mappings and memory usage counters

`src/memory/mmio` maps device register ranges into the kernel MMIO window with device attributes and gives two ways to reach a register: checked reads and writes that admit an access only wholly inside a mapped region and aligned to its width, and the `Mmio` accessor for code that already vouches for its address. `src/memory/stats.rs` holds two byte counters for memory use. Part of [Memory and paging](memory-and-paging.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    drv[platform code] -->|map_device_memory| mgr[MmioManager]
    mgr -->|take| win[MMIO window ranges]
    mgr -->|map_page| pt[kernel page tables]
    drv -->|read32, write32| chk[validate_access]
    chk -->|Inside| reg[device register]
    chk -->|Outside, Misaligned| err[MmioError]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class drv,mgr,win,pt,chk,reg ring0
    class err refused
```

## Mapping a region

One `MmioManager` behind a spin mutex holds the mapped regions keyed by virtual address and the free ranges of the window from `layout::MMIO_BASE` for `layout::MMIO_SIZE` bytes ([`src/memory/mmio/manager/api.rs:30`](../../src/memory/mmio/manager/api.rs#L30 "MMIO_MANAGER"), [`src/memory/mmio/manager/core/types.rs:27-43`](../../src/memory/mmio/manager/core/types.rs#L27-L43 "MmioManager")). `map_mmio` initializes the manager on first use ([`src/memory/mmio/manager/api.rs:36-42`](../../src/memory/mmio/manager/api.rs#L36-L42 "map_mmio")).

`map_region` refuses a zero size with `InvalidSize` and an unaligned physical base with `NotPageAligned`, takes a page-rounded virtual range, maps each page with overflow-checked offsets, then records the region and its statistics ([`src/memory/mmio/manager/core/map.rs:30-58`](../../src/memory/mmio/manager/core/map.rs#L30-L58 "map_region")). `unmap_region` unmaps every page and gives the range back to the window ([`src/memory/mmio/manager/core/map.rs:60-77`](../../src/memory/mmio/manager/core/map.rs#L60-L77 "unmap_region")). `VaRanges` keeps freed ranges by base, merges neighbours, takes first-fit and lowers its top cursor when the last free range reaches it ([`src/memory/mmio/manager/core/va_ranges.rs:42-79`](../../src/memory/mmio/manager/core/va_ranges.rs#L42-L79 "take")); it is pure so `kernel_proofs` holds it ([`src/memory/mmio/manager/core/va_ranges.rs:22`](../../src/memory/mmio/manager/core/va_ranges.rs#L22 "kernel_proofs")).

| Flags | Cacheable | Write combining | User | Executable |
|---|---|---|---|---|
| `MmioFlags::device()` | no | no | no | no |
| `MmioFlags::framebuffer()` | no | yes | no | no |
| `MmioFlags::user_device()` | no | no | yes | no |

The three constructors are in [`src/memory/mmio/types/flags.rs:28-38`](../../src/memory/mmio/types/flags.rs#L28-L38 "device"); every mapping is present and writable ([`src/memory/mmio/types/flags.rs:41`](../../src/memory/mmio/types/flags.rs#L41 "VM_FLAG_PRESENT")). `map_page` maps a write-combining page through PAT write-through once `pat::wc_ready` says every CPU has the entry, else uncached; an uncached page also gets `DEVICE` ([`src/memory/mmio/manager/core/map_page.rs:51-58`](../../src/memory/mmio/manager/core/map_page.rs#L51-L58 "VM_FLAG_WRITE_COMBINE"), [`src/memory/mmio/manager/core/map_page.rs:68-75`](../../src/memory/mmio/manager/core/map_page.rs#L68-L75 "write_combining")).

## Reaching a register

The checked calls `read8` to `read64` and `write8` to `write64` take the manager lock, run `validate_access` and make the access with the lock still held, so no unmap runs during it ([`src/memory/mmio/manager/io.rs:83-93`](../../src/memory/mmio/manager/io.rs#L83-L93 "MmioResult"), [`src/memory/mmio/manager/io_write.rs:83-93`](../../src/memory/mmio/manager/io_write.rs#L83-L93 "MmioResult")). `validate_access` finds the region holding the base and asks `fit` ([`src/memory/mmio/manager/core/query.rs:34-47`](../../src/memory/mmio/manager/core/query.rs#L34-L47 "validate_access")):

[`src/memory/mmio/types/span.rs:30-41`](../../src/memory/mmio/types/span.rs#L30-L41 "fit")
```rust
pub(crate) const fn fit(base: u64, len: u64, addr: u64, size: u64) -> Fit {
    let (Some(end), Some(top)) = (addr.checked_add(size), base.checked_add(len)) else {
        return Fit::Outside;
    };
    if addr < base || end > top {
        Fit::Outside
    } else if size == 0 || !addr.is_multiple_of(size) {
        Fit::Misaligned
    } else {
        Fit::Inside
    }
}
```

The volatile access sits between two compiler fences and counts in `MMIO_STATS` ([`src/memory/mmio/ops/read_validated.rs:80-91`](../../src/memory/mmio/ops/read_validated.rs#L80-L91 "read64_at")). The caller still vouches for the device protocol ([`src/memory/mmio/manager/io.rs:27-31`](../../src/memory/mmio/manager/io.rs#L27-L31 "Safety")).

`Mmio<T>` is a typed accessor over one register; `from_addr` is unsafe and its caller promises a mapped, aligned, device-attribute register for the life of the handle, since the type tracks no lifetime ([`src/memory/mmio/ordering/accessor.rs:36-57`](../../src/memory/mmio/ordering/accessor.rs#L36-L57 "Mmio")). It offers relaxed, acquire and release accesses over the per-architecture backend ([`src/memory/mmio/ordering/ops.rs:21-65`](../../src/memory/mmio/ordering/ops.rs#L21-L65 "Mmio"), [`src/memory/mmio/ordering/backend.rs:21-23`](../../src/memory/mmio/ordering/backend.rs#L21-L23 "mmio_order")); acquire and release order only against the same thread ([`src/memory/mmio/ordering/ops.rs:42-44`](../../src/memory/mmio/ordering/ops.rs#L42-L44 "acquire")). `MmioRegion::accessor` returns `None` for an offset outside the region or unaligned for `T` ([`src/memory/mmio/types/region.rs:73-86`](../../src/memory/mmio/types/region.rs#L73-L86 "accessor")). The fences are `fence_writes`, `fence_reads` and `fence_full`, the last the only one that orders a store before a load across mixed mappings ([`src/memory/mmio/ordering/fence.rs:23-43`](../../src/memory/mmio/ordering/fence.rs#L23-L43 "MMIO")).

`MmioError` has eleven cases ([`src/memory/mmio/error/types.rs:22-34`](../../src/memory/mmio/error/types.rs#L22-L34 "MmioError")); `is_fatal` marks an exhausted window and map or unmap failures ([`src/memory/mmio/error/methods.rs:21-23`](../../src/memory/mmio/error/methods.rs#L21-L23 "MmioError")).

## Who calls it

- Platform code maps device windows with `map_device_memory`: the local APIC ([`src/arch/x86_64/interrupt/apic/mmio.rs:81`](../../src/arch/x86_64/interrupt/apic/mmio.rs#L81 "map_device_memory")), the HPET ([`src/arch/x86_64/time/hpet.rs:58`](../../src/arch/x86_64/time/hpet.rs#L58 "map_device_memory")), a VT-d unit ([`src/arch/x86_64/iommu/unit/probe.rs:80`](../../src/arch/x86_64/iommu/unit/probe.rs#L80 "map_device_memory")) and one PCI BAR page ([`src/drivers/pci/bar_page.rs:33-35`](../../src/drivers/pci/bar_page.rs#L33-L35 "map_device_memory")).
- The boot framebuffer is mapped with `map_framebuffer` ([`src/kernel_core/init/framebuffer/init.rs:52`](../../src/kernel_core/init/framebuffer/init.rs#L52 "map_framebuffer")).
- The broker reads `list_regions` to learn the memory type the kernel already uses for a physical range ([`src/hardware/broker/mmio/map_type.rs:35-43`](../../src/hardware/broker/mmio/map_type.rs#L35-L43 "kernel_view")).

## Memory usage counters

`src/memory/stats.rs` keeps `USED_BYTES` and `TOTAL_BYTES` as atomics ([`src/memory/stats.rs:19-20`](../../src/memory/stats.rs#L19-L20 "USED_BYTES")), with `init`, `add_used` and `sub_used` to move them ([`src/memory/stats.rs:22-32`](../../src/memory/stats.rs#L22-L32 "init")) and readers in bytes, MiB and percent; `usage_percent` answers 0 when the total is unset ([`src/memory/stats.rs:54-60`](../../src/memory/stats.rs#L54-L60 "usage_percent")). `src/memory/mod.rs` declares it public ([`src/memory/mod.rs:56`](../../src/memory/mod.rs#L56 "stats")); no code under `src` calls these functions on 2026-12-21.

## Limits

- The checked accessors do not judge the device: a read at a legal offset can still break a register protocol ([`src/memory/mmio/manager/io.rs:30-31`](../../src/memory/mmio/manager/io.rs#L30-L31 "vouches")).
- `map_region` takes a page-aligned physical base only ([`src/memory/mmio/manager/core/map.rs:39-41`](../../src/memory/mmio/manager/core/map.rs#L39-L41 "PAGE_SIZE")).
- Without PAT a framebuffer page stays uncached ([`src/memory/mmio/manager/core/map_page.rs:74`](../../src/memory/mmio/manager/core/map_page.rs#L74 "NO_CACHE")).

## Check it yourself

```sh
cargo test --manifest-path userland/kernel_proofs/Cargo.toml mmio_va
cargo test --manifest-path userland/kernel_proofs/Cargo.toml mmio_fit
grep -rn "crate::memory::mmio::" src --include=*.rs
```
