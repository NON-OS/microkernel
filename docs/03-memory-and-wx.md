# 3. Memory and W^X

Every process has its own address space, and no page in it is ever writable
and executable at once: the page manager refuses that pair on every mapping
path ([`src/memory/paging/manager/mapping/map.rs:78`](../src/memory/paging/manager/mapping/map.rs#L78 "is_wx_violation")).
A native process gains execute on a page only when the page is mapped; after
that, `MkMprotect` can take rights away but never add execute, and never adds
write to a page the program may run. Where Linux refuses the same case, the
refusal uses its errno. A case only NONOS refuses answers EINVAL for write
with execute or more than 2560 MiB, EPERM for a fixed `MkMmap` address
outside user space or on a device window, and EACCES for a page change the
execute and RELRO rules forbid.

## 3.1 What a mapping may ask for

`MkMmap` takes read, write, execute and `MAP_GUARDED`. It refuses with EINVAL:
an unknown bit, `MAP_GUARDED` at a fixed address, and write with execute
([`src/syscall/microkernel/memory/consts.rs:44`](../src/syscall/microkernel/memory/consts.rs#L44 "flags_refused")).
It also refuses with EINVAL a length of 0, a length over 2560 MiB, an unaligned
fixed address, and a fixed range that is already mapped. A fixed address outside
user space or on a device window gets EPERM
([`src/syscall/microkernel/memory/mmap.rs:25`](../src/syscall/microkernel/memory/mmap.rs#L25 "sys_mmap")).

Every new page is backed by a fresh frame and zeroed before it is mapped, so a
process never reads what an earlier owner left there
([`src/syscall/microkernel/memory/va/map_fresh.rs:34`](../src/syscall/microkernel/memory/va/map_fresh.rs#L34 "map_fresh")).
With `MAP_GUARDED`, the kernel keeps an unmapped page on each side of a range
it chooses, so a stack that overruns its range faults instead of writing into
the next mapping
([`src/syscall/microkernel/memory/va/reserve_va.rs:59`](../src/syscall/microkernel/memory/va/reserve_va.rs#L59 "reserve_va_guarded")).

`PROT_NONE` keeps the frame mapped but clears the user bit, so any access from
the program faults
([`src/syscall/microkernel/memory/page_bits.rs:39`](../src/syscall/microkernel/memory/page_bits.rs#L39 "page_bits")).

## 3.2 What a change may ask for

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TB
    c["MkMprotect, ring 3<br/>address, length, protection"]:::ring3
    k["call_pages<br/>alignment, length, protection"]:::ring0
    p["page_refusal<br/>each page under the space lock"]:::ring0
    ch["reprotect every page<br/>TLB round on each CPU"]:::ring0
    i["EINVAL"]:::refused
    n["ENOMEM"]:::refused
    a["EACCES"]:::refused
    ok["0 to the caller"]:::ring3
    c --> k
    k -->|"unaligned, unknown bit,<br/>write with execute, over 2560 MiB"| i
    k -->|"wraps or leaves user space"| n
    k -->|"call accepted"| p
    k -->|"length 0"| ok
    p -->|"a page unmapped,<br/>no memory for the view"| n
    p -->|"gains execute, write on code,<br/>write on RELRO, held page"| a
    p -->|"every page may take it"| ch
    ch -->|"a page changed underneath"| n
    ch -->|"every page changed"| ok
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
```

- The call is checked first, in the order Linux uses
  ([`src/syscall/microkernel/memory/protect_rule.rs:54`](../src/syscall/microkernel/memory/protect_rule.rs#L54 "call_pages")).
- Then every page is checked before any of them changes, under the lock of
  the address space
  ([`src/syscall/microkernel/memory/mprotect.rs:38`](../src/syscall/microkernel/memory/mprotect.rs#L38 "sys_mprotect")).
  A page refuses with EACCES when it would gain execute, when it can run and
  would gain write, when it lies in the RELRO span, or when the caller does
  not own it: the shared clock frame, a surface, a device window, or a page
  larger than 4 KiB
  ([`src/syscall/microkernel/memory/protect_rule.rs:87`](../src/syscall/microkernel/memory/protect_rule.rs#L87 "page_refusal")).
- A page whose frame changed between the check and the change stays as it
  was, with every page after it, and the call answers ENOMEM, as Linux does
  for a page gone from the range ([`protect_range.rs:80`](../src/syscall/microkernel/memory/protect_range.rs#L80 "space.change")).

## 3.3 What the loader and the CPU add

- The ELF loader refuses a segment that is both writable and executable
  ([`src/elf/loader/core/load_segment/run.rs:30`](../src/elf/loader/core/load_segment/run.rs#L30 "load_segment")).
  After relocation, it removes write from the `PT_GNU_RELRO` span, so a
  capsule cannot rewrite its own GOT
  ([`src/elf/loader/core/relro.rs:45`](../src/elf/loader/core/relro.rs#L45 "enforce_relro")).
- The MMU setup refuses a CPU without no-execute, since the direct map
  that reaches every user page relies on the NX bit. It then turns on SMEP,
  SMAP and UMIP where the CPU has them, and CR0.WP always, and records each
  one from a read of the register afterwards, not from the request
  ([`src/memory/mmu/mmu/protect/apply.rs:26`](../src/memory/mmu/mmu/protect/apply.rs#L26 "apply")).

## 3.4 Limits

- SMEP, SMAP and UMIP are set only on a CPU that reports them, and a
  hypervisor can drop the write. A release build stops at boot without SMEP
  or SMAP ([`protection.rs:58`](../src/memory/mmu/types/protection.rs#L58 "release_boot_refusal"));
  a development build records them as off and goes on. Missing UMIP is
  logged, never fatal. A CPU started later that ends up weaker than the boot
  CPU runs no user code ([`src/smp/ap/user_setup.rs:48`](../src/smp/ap/user_setup.rs#L48 "finish")).
- A native program cannot write code and then run it, as a JIT does: no page
  gains execute after it is mapped. A Linux guest can when its app policy
  grants `JIT`: its supervisor moves pages from write to execute, never to
  both ([`src/process/foreign/peer_protect.rs:35`](../src/process/foreign/peer_protect.rs#L35 "sys_peer_protect"),
  [`prot.rs:54`](../userland/capsule_linux/src/linux/call/mem/prot.rs#L54 "may_jit"));
  see [the Linux box](using/linux-box.md).
- Execute, once taken away, cannot come back: a code page set to
  `PROT_NONE` or `PROT_READ` refuses a later `PROT_EXEC` with EACCES, where
  Linux allows it.
- Details of frames, the buddy allocator and the kernel heap:
  [memory and paging](kernel/memory-and-paging.md).

## 3.5 Check it yourself

```
(cd userland/kernel_proofs && cargo test mprotect_rule)   # needs the crates.io index
grep -n "fn flags_refused" -A4 src/syscall/microkernel/memory/consts.rs
```

The proof crate includes `protect_rule.rs` from the kernel with `#[path]`, so
the tests run against the same code the kernel uses.
