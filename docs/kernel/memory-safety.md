# Memory safety checks

The access validator, corruption canary, access-pattern analysis, guard regions and stack check in `src/memory/safety`, and who reaches them; part of [The kernel](README.md).

## Where it sits

`src/memory` declares the module `safety` ([`src/memory/mod.rs:55`](../../src/memory/mod.rs#L55 "safety")), which re-exports its error type, its manager functions and its types ([`src/memory/safety/mod.rs:20-27`](../../src/memory/safety/mod.rs#L20-L27 "SafetyResult")). The public functions are `init`, `set_protection_level`, `validate_execute`, `get_guard_regions`, `verify_stack_integrity`, `check_integrity`, `get_stats`, `last_corruption_check` and the table `REGIONS` ([`src/memory/safety/manager/mod.rs:32-36`](../../src/memory/safety/manager/mod.rs#L32-L36 "verify_stack_integrity")).

Two paths reach it. `init_all_memory_subsystems` calls `safety::init` after the heap and the allocator ([`src/memory/unified/system.rs:23-34`](../../src/memory/unified/system.rs#L23-L34 "Safety module init failed")); `src/memory` re-exports that function and no code in `src` calls it ([`src/memory/mod.rs:72`](../../src/memory/mod.rs#L72 "init_all_memory_subsystems")). `verify_kernel_data_integrity` calls `verify_stack_integrity` ([`src/memory/hardening/manager/verify/integrity.rs:74`](../../src/memory/hardening/manager/verify/integrity.rs#L74 "verify_stack_integrity")), and the rootkit scan of [Security monitoring](security-monitoring.md#the-rootkit-scanner) calls that. The architecture class table marks the folder dead ([`docs/architecture/classes.tsv:128`](../architecture/classes.tsv#L128 "dead")).

## Tracked regions

`MemorySafety` holds the tracked regions, the protection level, a corruption detector, the access history and an init flag ([`src/memory/safety/manager/state.rs:30-36`](../../src/memory/safety/manager/state.rs#L30-L36 "MemorySafety")). Before `init` the level is `Basic` and there are no regions ([`src/memory/safety/manager/state.rs:94-106`](../../src/memory/safety/manager/state.rs#L94-L106 "ProtectionLevel::Basic")). `initialize` runs once by compare-and-swap; it copies `REGIONS` in and raises the level to `Paranoid`, and a second call returns `Ok` and changes nothing ([`src/memory/safety/manager/state.rs:112-122`](../../src/memory/safety/manager/state.rs#L112-L122 "compare_exchange")). `set_protection_level` refuses before `init` ([`src/memory/safety/manager/api.rs:28-34`](../../src/memory/safety/manager/api.rs#L28-L34 "set_protection_level")).

| Region | Range | Level | Read, write, execute | Where |
|---|---|---|---|---|
| Kernel Text | `KERNEL_BASE` to `KERNEL_BASE + 0x400000`, 4 MiB | `Cryptographic` | read, execute | [`src/memory/safety/manager/state.rs:39-48`](../../src/memory/safety/manager/state.rs#L39-L48 "Kernel Text") |
| Kernel Heap | `KHEAP_BASE` for `KHEAP_SIZE` | `Paranoid` | read, write | [`src/memory/safety/manager/state.rs:49-58`](../../src/memory/safety/manager/state.rs#L49-L58 "Kernel Heap") |
| Direct Map | `DIRECTMAP_BASE` for `DIRECTMAP_SIZE` | `Basic` | read, write | [`src/memory/safety/manager/state.rs:59-68`](../../src/memory/safety/manager/state.rs#L59-L68 "Direct Map") |
| MMIO Space | `MMIO_BASE` for `MMIO_SIZE` | `Paranoid` | read, write | [`src/memory/safety/manager/state.rs:69-78`](../../src/memory/safety/manager/state.rs#L69-L78 "MMIO Space") |
| VGA Buffer | `0xB8000` to `0xB8FA0`, 4000 bytes | `Basic` | read, write | [`src/memory/safety/manager/state.rs:79-88`](../../src/memory/safety/manager/state.rs#L79-L88 "VGA Buffer"), [`src/memory/safety/constants.rs:44-47`](../../src/memory/safety/constants.rs#L44-L47 "VGA_BUFFER_END") |

No region is user accessible. The levels are ordered `None` < `Basic` < `Paranoid` < `Cryptographic` ([`src/memory/safety/types/protection_level.rs:20-26`](../../src/memory/safety/types/protection_level.rs#L20-L26 "Cryptographic")). A region contains a range when its start is at or above the region start and its saturating end is at or below the region end ([`src/memory/safety/types/memory_region.rs:61-68`](../../src/memory/safety/types/memory_region.rs#L61-L68 "contains_range")).

## Access validation

`validate_access` checks in this order, and the first failure is the answer ([`src/memory/safety/manager/validate.rs:29-67`](../../src/memory/safety/manager/validate.rs#L29-L67 "validate_access")):

1. Not initialised: `NotInitialized`.
2. Address 0: `NullPointer`.
3. Address plus size overflows 64 bits: `AddressOverflow`.
4. Size of a page or more at an address that is not page aligned: `BadAlignment`.
5. No tracked region contains the range: `UnmappedAccess`.
6. The region forbids the access type: `ReadViolation`, `WriteViolation` or `ExecuteViolation`.
7. The access is recorded; in a region at `Paranoid` or above, the corruption check runs.

The only public entry is `validate_execute`, the execute form ([`src/memory/safety/manager/api.rs:36-38`](../../src/memory/safety/manager/api.rs#L36-L38 "validate_execute")). `record_access` appends address, size, counter time and type, and drops the oldest once more than `ACCESS_HISTORY_MAX`, 1000 records, are held ([`src/memory/safety/manager/validate.rs:69-77`](../../src/memory/safety/manager/validate.rs#L69-L77 "ACCESS_HISTORY_MAX"), [`src/memory/safety/constants.rs:23`](../../src/memory/safety/constants.rs#L23 "ACCESS_HISTORY_MAX")).

## Corruption canary

The canary of an address is `CANARY_BASE * addr + CANARY_MIX_CONSTANT` with wrapping arithmetic ([`src/memory/safety/manager/corruption.rs:46-49`](../../src/memory/safety/manager/corruption.rs#L46-L49 "generate_canary"), [`src/memory/safety/constants.rs:20`](../../src/memory/safety/constants.rs#L20 "CANARY_BASE"), [`src/memory/safety/constants.rs:41`](../../src/memory/safety/constants.rs#L41 "CANARY_MIX_CONSTANT")). `check_corruption` stamps the check time, reads `size / 8` words of 8 bytes unaligned from the start address, and fails with `CorruptionDetected` and one more violation at the first word equal to the canary or its complement ([`src/memory/safety/manager/corruption.rs:27-44`](../../src/memory/safety/manager/corruption.rs#L27-L44 "check_corruption")).

## Access-pattern analysis

`check_integrity` refuses before `init`, else runs `analyze_patterns` over the history ([`src/memory/safety/manager/stats.rs:26-31`](../../src/memory/safety/manager/stats.rs#L26-L31 "check_integrity")). It slides two windows and reports a `MemoryAnomaly` for each window that matches ([`src/memory/safety/manager/patterns.rs:27-50`](../../src/memory/safety/manager/patterns.rs#L27-L50 "analyze_patterns"), [`src/memory/safety/types/anomaly.rs:20-24`](../../src/memory/safety/types/anomaly.rs#L20-L24 "MemoryAnomaly")).

| Pattern | Window | Rule | Where |
|---|---|---|---|
| Buffer overflow | 10 records | 5 successive writes, each 1 to 63 bytes above the write before it; reads between them do not break the run | [`src/memory/safety/manager/patterns.rs:52-70`](../../src/memory/safety/manager/patterns.rs#L52-L70 "SEQUENTIAL_WRITE_THRESHOLD"), [`src/memory/safety/constants.rs:26-32`](../../src/memory/safety/constants.rs#L26-L32 "SEQUENTIAL_WRITE_GAP") |
| Use after free | 50 records | first and last record at the same address, more than 1,000,000 counter ticks apart; reported with confidence 0.8 | [`src/memory/safety/manager/patterns.rs:72-79`](../../src/memory/safety/manager/patterns.rs#L72-L79 "UAF_TIME_THRESHOLD"), [`src/memory/safety/constants.rs:35-38`](../../src/memory/safety/constants.rs#L35-L38 "UAF_TIME_THRESHOLD") |

The counter is the CPU time counter, `read_time_counter` ([`src/memory/safety/manager/helpers.rs:22-24`](../../src/memory/safety/manager/helpers.rs#L22-L24 "read_time_counter")).

## Guard regions and the stack check

`get_guard_regions` lists a stack guard below and above every stack region, each `guard_size` bytes, and a heap guard of one page below and one above the kernel heap ([`src/memory/safety/manager/guards.rs:24-52`](../../src/memory/safety/manager/guards.rs#L24-L52 "HeapGuard")). A guard counts as compromised when its address or size is 0, or when any page in it translates to a mapping ([`src/memory/safety/manager/helpers.rs:26-42`](../../src/memory/safety/manager/helpers.rs#L26-L42 "is_guard_compromised")).

`verify_stack_integrity` fails when any stack guard is compromised. It then finds the stack region that holds the current stack pointer and fails unless the top 8-byte word of that region equals `CANARY_BASE` ([`src/memory/safety/manager/stack_verify.rs:26-53`](../../src/memory/safety/manager/stack_verify.rs#L26-L53 "CANARY_BASE")). The guard pages themselves are described on [Memory and paging](memory-and-paging.md#stack-guards).

## Errors and reports

`MemoryError` has nine variants ([`src/memory/safety/error/types.rs:23-34`](../../src/memory/safety/error/types.rs#L23-L34 "MemoryError")), each with a message from `as_str`; `is_recoverable` is true for `NotInitialized` and `BadAlignment` only ([`src/memory/safety/error/methods.rs:23-39`](../../src/memory/safety/error/methods.rs#L23-L39 "is_recoverable")). `get_stats` returns the violation count, the level, the region count and the history length, and `last_corruption_check` the counter time of the last check ([`src/memory/safety/manager/stats.rs:33-44`](../../src/memory/safety/manager/stats.rs#L33-L44 "last_corruption_check")).

## Tests

No proof crate under `userland` mounts a file of `src/memory/safety`.
