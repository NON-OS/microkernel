# ADR 0004: the bounds of a staged spawn and the shares it draws from

Part of [ADR 0004](0004-spawn-image-staged-in-frames.md), status accepted
with conditions after the third security review. Every bound
below is a pure function of `usable` and constants, in a new pure file
beside [`bounds.rs`](../src/syscall/microkernel/capsule_load/bounds.rs#L27 "ELF_MAX"),
so `kernel_proofs` holds it.

## The class of a call

| Class | Who it is charged to | Image bound |
|---|---|---|
| broker | a load the installer makes for a launcher, a holder of SpawnWindow | `IMAGE_BYTES_MAX`, 256 MiB, `IMAGE_PAGES_MAX` pages |
| spawn | a program that holds ProcessSpawn and not SpawnWindow | `OPEN_BYTES_MAX`, 16 MiB, until a later record raises it |
| open | a program that holds neither | `OPEN_BYTES_MAX`, 16 MiB, today `ELF_MAX` |

The class is read from the caps of the program the call is charged to,
as [`handle.rs:97`](../src/syscall/microkernel/capsule_load/handle.rs#L97 "starts_children")
reads caps today. In the first release only the installer stages, and a
broker call is charged to the attested parent it names, only when the
kernel finds that parent waiting on the request the installer took last,
never to the installer itself ([installer](0004-spawn-image-staged-in-frames-installer.md)).
ProcessSpawn is held by the development Terminal
([`src/userspace/capsule_terminal/spawn.rs:61`](../src/userspace/capsule_terminal/spawn.rs#L61 "dev_build_caps"))
and by any signed capsule whose manifest asks for it, such as
[`capsule_js`](../userland/capsule_js/Capsule.mk) for `os.exec`.

## Frames

`usable` is [`total_memory`](../src/memory/phys/allocator/query.rs#L37 "total_memory")
divided by the page size.

| Bound | Value | Meaning |
|---|---|---|
| `STAGE_TOTAL` | `min(131 072, usable / 8)` | staged by all calls at once: at most an eighth of RAM |
| `STAGE_GROUP` | `min(65 536, STAGE_TOTAL / 2)` | staged by one account at once, Live and Dying runs together |
| `BROKER_SHARE` | `STAGE_GROUP` | reserved for the broker class: `min(IMAGE_PAGES_MAX, STAGE_GROUP)` |
| `OPEN_SHARE` | `min(8 192, STAGE_TOTAL / 4)` | reserved for the open class; one account holds at most `OPEN_SHARE / 2` |
| `SPAWN_SHARE` | `STAGE_TOTAL - BROKER_SHARE - OPEN_SHARE` | the rest, for the spawn class, at least `STAGE_TOTAL / 4` |
| `FRAME_RESERVE` | 4 096 frames, unchanged | [`image_pages.rs:29`](../src/elf/loader/core/image_pages.rs#L29 "FRAME_RESERVE") |

The three shares are carved out of `STAGE_TOTAL`, not capped inside it: a
class draws from its own share alone, so a class filling its share leaves
the other two whole.

| RAM | `STAGE_TOTAL` | broker | open | spawn |
|---|---|---|---|---|
| 512 MiB | 16 384 | 8 192 | 4 096 | 4 096 |
| 1 GiB | 32 768 | 16 384 | 8 192 | 8 192 |
| 4 GiB and more | 131 072 | 65 536 | 8 192 | 57 344 |

On 1 GiB the installer stages `compile.elf` (7 280 frames) and not an
image of 256 MiB. Below 512 MiB the open share holds less than one image
of 16 MiB, and such a call is refused ENOMEM.

## The account of a thread group

Every thread is its own pid, and a budget keyed by pid let a capsule take
it once per thread it started (NKA-2026-052,
[`demand_book.rs:27`](../src/memory/paging/manager/faults/demand_book.rs#L27 "thread group")).
A budget keyed by `tgid` ([`pcb.rs:38`](../src/process/core/pcb.rs#L38 "tgid"))
is no better: a tgid is a pid, and a pid is handed out again once the
process table and the capability table let it go
([`pid.rs:31`](../src/process/core/table/pid.rs#L31 "pid_taken")), while a
member of the old group may still be mid-copy.

So each process gets, when it is made, a `StageAccount` held by `Arc`, as
the process control block holds its mmap allocator
([`src/process/core/pcb.rs:110`](../src/process/core/pcb.rs#L110 "mmap_va")); every thread
takes the `Arc` of its process, and a child a tool starts takes the
`Arc` of the tool ([ADR 0006](0006-clang-lld-image-bound-root.md)). The
account carries a token from a 64-bit
count raised once per account and never reused in a boot, and, per
class, the entries and frames charged to it, `Live` and `Dying` together,
and its rate. An entry of the books holds a clone of the `Arc` it is
charged to and gives its charge back only when its run is freed. Nothing
looks an account up by pid or tgid: a process given a pid used again gets
a new account, which reads 0.

## Entries

The books are a fixed table of `STAGE_ENTRIES` = 64 entries, one per call
in flight; a thread is in one system call at a time.

| Class | Entries | Per account, `Live` and `Dying` |
|---|---|---|
| broker | 4 | 4 |
| open | 8 | 2 |
| spawn | 52 | 8 |

A start of `MkToolchainStart` of ADR 0024, a chain start included, is a
broker call charged to the account of the Terminal, and every such start
together holds at most one broker entry, `Live` or `Dying`: a second is
EAGAIN before its take, so three stay for the installer
([start](0024-toolchains-in-a-verified-region-start-bounds.md#one-broker-entry)).

A call whose class or account has no entry left is refused ENOMEM before
anything is copied, after its account has zeroed its own dying runs, the per class cap read as the [books](0004-spawn-image-staged-in-frames-books.md#the-charge-of-an-account) state it
([teardown](0004-spawn-image-staged-in-frames-teardown.md)). A thread that
kills a sibling mid-stage frees no room: the dying run stays charged to
the account until the drain frees it. Many groups together can fill the
share and entries of their own class, never another.

## Rates

Every class is rated per account: at most `STAGE_RATE` = 8 stages a
second for each class, kept in the account as a second and a count. A
ninth stage in the same second is refused EAGAIN before any frame is
claimed. There is no shared table of rows, so no number of groups can
make another account find its rate full.

## The search gate

The run search of step 8 (checks page) holds the allocator lock in
stretches ([alloc](0004-spawn-image-staged-in-frames-alloc.md)). At most
one search per class runs at a time, three in all, through a gate under
the lock of the books. A call that finds the gate of its class taken
yields and asks again, at most 8 times, then answers EAGAIN. A crowd of
one class never holds the gate of another.
