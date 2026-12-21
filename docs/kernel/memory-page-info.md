# Page info records and frame reference counts

`src/memory/page_info` keeps one record per tracked physical frame: its addresses, flags, a reference count and two timestamps, behind a locked global with a function API. It guarantees that a reference count never drops below zero: a decrement at zero is refused with `RefCountUnderflow`. Part of [Memory and paging](memory-and-paging.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    teardown[address space teardown] -->|release_frame| dec[decrement_ref_count]
    dec -->|dec_checked| rec[PageInfo record]
    dec -->|count reaches 0| free[remove_page, free frames]
    dec -->|count already 0| under[RefCountUnderflow]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class teardown,dec,rec,free ring0
    class under refused
```

## The record

`PageInfo` holds the physical address, an optional virtual address, `PageFlags`, `ref_count`, `allocation_time` and `last_access` ([`src/memory/page_info/types/info.rs:25-32`](../../src/memory/page_info/types/info.rs#L25-L32 "PageInfo")). A new record starts with a count of `INITIAL_REF_COUNT`, 1, and both timestamps from the time counter ([`src/memory/page_info/types/info.rs:35-45`](../../src/memory/page_info/types/info.rs#L35-L45 "physical_addr"), [`src/memory/page_info/constants.rs:42-43`](../../src/memory/page_info/constants.rs#L42-L43 "Initial"), [`src/memory/page_info/manager/api.rs:26-28`](../../src/memory/page_info/manager/api.rs#L26-L28 "get_timestamp")).

`PageFlags` is a `u32` with seven named bits: present, writable, user, dirty, accessed, locked and encrypted ([`src/memory/page_info/constants.rs:22-37`](../../src/memory/page_info/constants.rs#L22-L37 "flags"), [`src/memory/page_info/types/flags.rs:25-32`](../../src/memory/page_info/types/flags.rs#L25-L32 "PRESENT")). These are bookkeeping bits, not page-table bits.

The manager keys records by frame number, the physical address divided by the page size, in a `BTreeMap` behind the `PAGE_INFO_MANAGER` spin mutex ([`src/memory/page_info/manager/state.rs:25-28`](../../src/memory/page_info/manager/state.rs#L25-L28 "PageInfoManager"), [`src/memory/page_info/manager/state.rs:45-46`](../../src/memory/page_info/manager/state.rs#L45-L46 "PAGE_INFO_MANAGER")).

## Operations

| Function | What it does |
|---|---|
| `add_page` | Refuses with `TooManyPages` at `MAX_TRACKED_PAGES`, 1,000,000 records; inserts the record and counts it as total, mapped, dirty and locked as its fields say ([`src/memory/page_info/manager/ops.rs:29-52`](../../src/memory/page_info/manager/ops.rs#L29-L52 "add_page"), [`src/memory/page_info/constants.rs:39-40`](../../src/memory/page_info/constants.rs#L39-L40 "Maximum")) |
| `remove_page` | Removes the record and lowers the same counts, or `PageNotFound` ([`src/memory/page_info/manager/ops.rs:54-71`](../../src/memory/page_info/manager/ops.rs#L54-L71 "remove_page")) |
| `get_page_info` | A copy of the record, or `None` ([`src/memory/page_info/manager/ops.rs:73-76`](../../src/memory/page_info/manager/ops.rs#L73-L76 "get_page_info")) |
| `update_page_flags` | Replaces the flags, keeps the dirty and locked counts in step and records an access ([`src/memory/page_info/manager/update.rs:29-55`](../../src/memory/page_info/manager/update.rs#L29-L55 "update_flags")) |
| `increment_ref_count` | Raises the count, saturating at `u32::MAX` ([`src/memory/page_info/manager/update.rs:57-66`](../../src/memory/page_info/manager/update.rs#L57-L66 "increment_ref_count")) |
| `decrement_ref_count` | Lowers the count through `dec_checked`; `RefCountUnderflow` at zero ([`src/memory/page_info/manager/update.rs:68-82`](../../src/memory/page_info/manager/update.rs#L68-L82 "decrement_ref_count")) |
| `get_page_stats`, `get_stats_snapshot`, `page_count` | Read the `PageStats` counters ([`src/memory/page_info/manager/api.rs:52-74`](../../src/memory/page_info/manager/api.rs#L52-L74 "get_page_stats")) |

The decrement rule is factored out so it holds no page table ([`src/memory/page_info/manager/refcount.rs:17-21`](../../src/memory/page_info/manager/refcount.rs#L17-L21 "decrement_ref_count")). The Lean model `Nonos.Refcount` states the same rule for its own count: a decrement of zero stays zero ([`verification/lean/Nonos/Refcount.lean:46`](../../verification/lean/Nonos/Refcount.lean#L46 "dec_zero_stays_zero")).

[`src/memory/page_info/manager/refcount.rs:25-31`](../../src/memory/page_info/manager/refcount.rs#L25-L31 "dec_checked")
```rust
pub(crate) const fn dec_checked(ref_count: u32) -> Option<u32> {
    if ref_count == 0 {
        None
    } else {
        Some(ref_count - 1)
    }
}
```

`PageInfoError` has seven cases ([`src/memory/page_info/error/types.rs:23-31`](../../src/memory/page_info/error/types.rs#L23-L31 "PageInfoError")); `is_recoverable` marks not-found and already-exists ([`src/memory/page_info/error/methods.rs:35-37`](../../src/memory/page_info/error/methods.rs#L35-L37 "is_recoverable")).

## Who calls it

`release_frame`, used when a process address space frees its page tables, skips device leaves, decrements the count of the frame and, when the count reaches zero, removes the record and frees the frame or the contiguous run ([`src/process/address_space/frame_ref.rs:29-46`](../../src/process/address_space/frame_ref.rs#L29-L46 "release_frame")). `free_tables` calls it for 1 GiB, 2 MiB and 4 KiB leaves ([`src/process/address_space/free_tables.rs:54`](../../src/process/address_space/free_tables.rs#L54 "release_frame"), [`src/process/address_space/free_tables.rs:92`](../../src/process/address_space/free_tables.rs#L92 "release_frame")).

## Limits

- The statistics are relaxed atomic counters and the timestamps are raw time counter ticks, in a backend-defined unit ([`src/memory/page_info/types/stats.rs:41-43`](../../src/memory/page_info/types/stats.rs#L41-L43 "increment_total"), [`src/arch/cpu/read_time_counter.rs:22`](../../src/arch/cpu/read_time_counter.rs#L22 "unit")).
- The legacy string conversion maps any string other than "Page not found" to `InvalidAddress` ([`src/memory/page_info/error/types.rs:41-47`](../../src/memory/page_info/error/types.rs#L41-L47 "PageInfoError")).

## Check it yourself

```sh
grep -n "dec_checked" src/memory/page_info/manager/*.rs
grep -rn "page_info::" src --include=*.rs
```
