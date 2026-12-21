# Process stand-ins and the process record

This page covers the stand-in modules that answer the foreign, peer, seal and thread redirect calls on an architecture that hosts no guest, and the `Process` record the shutdown walks read; part of [The kernel](README.md), next to [Processes and capsule spawn](processes-and-spawn.md).

## Which module is built

`src/process/mod.rs` picks the module behind each name by target architecture ([`src/process/mod.rs:25-37`](../../src/process/mod.rs#L25-L37 "foreign_absent")):

| Name | x86_64 and aarch64 | riscv64 |
|---|---|---|
| `process::foreign` | `foreign/` | `foreign_absent.rs` |
| `process::redirect` | `redirect/` | `redirect_absent.rs` |

`foreign_absent.rs` mounts the three files on this page as its submodules `peer`, `query` and `seal`, and re-exports all of `peer` and `query` ([`src/process/foreign_absent.rs:32-39`](../../src/process/foreign_absent.rs#L32-L39 "peer")). Callers name the same paths on every architecture, such as `process::foreign::is_foreign` or `process::foreign::seal::measured`, so only the module behind the name changes. The foreign calls are described in [Foreign processes](../abi/syscalls-foreign-processes.md#foreign-processes).

Every call that would act on a guest returns `ERRNO_NOSYS`, -38 ([`src/syscall/microkernel/errnos.rs:47`](../../src/syscall/microkernel/errnos.rs#L47 "ERRNO_NOSYS")).

## The peer calls

`foreign_absent_peer.rs` holds the eight calls that reach into the memory of a guest: `sys_peer_map`, `sys_peer_copy`, `sys_peer_read_rows`, `sys_peer_pin`, `sys_peer_unpin`, `sys_peer_protect`, `sys_peer_tls` and `sys_peer_unmap`. Each ignores its arguments and returns `ERRNO_NOSYS` ([`src/process/foreign_absent_peer.rs:22-59`](../../src/process/foreign_absent_peer.rs#L22-L59 "sys_peer_map")).

## The queries

`foreign_absent_query.rs` answers the questions the rest of the kernel asks about guests, as if none exists:

| Function | Answer | Asked by |
|---|---|---|
| `is_foreign(pid)` | false ([`src/process/foreign_absent_query.rs:22-24`](../../src/process/foreign_absent_query.rs#L22-L24 "is_foreign")) | surface sharing, demand faults, exit ([`src/memory/paging/manager/faults/demand_refuse.rs:59`](../../src/memory/paging/manager/faults/demand_refuse.rs#L59 "is_foreign")) |
| `lazy_fault(va)` | false: no guest page is backed on a fault ([`src/process/foreign_absent_query.rs:27-29`](../../src/process/foreign_absent_query.rs#L27-L29 "lazy_fault")) | the fault address check ([`src/interrupts/handlers/exceptions/fault_address.rs:42`](../../src/interrupts/handlers/exceptions/fault_address.rs#L42 "lazy_fault")) |
| `supervisor_of(pid)` | `None` ([`src/process/foreign_absent_query.rs:31-33`](../../src/process/foreign_absent_query.rs#L31-L33 "supervisor_of")) | kill, job, teardown ([`src/process/exit/teardown.rs:90`](../../src/process/exit/teardown.rs#L90 "supervisor_of")) |
| `without_peer_calls(asid, f)` | runs `f` at once: no peer call can be in flight ([`src/process/foreign_absent_query.rs:36-38`](../../src/process/foreign_absent_query.rs#L36-L38 "without_peer_calls")) | address space release ([`src/process/address_space/lifecycle/release.rs:51`](../../src/process/address_space/lifecycle/release.rs#L51 "without_peer_calls")) |
| `note_signal_death` | does nothing ([`src/process/foreign_absent_query.rs:40`](../../src/process/foreign_absent_query.rs#L40 "note_signal_death")) | teardown ([`src/process/exit/teardown.rs:51`](../../src/process/exit/teardown.rs#L51 "note_signal_death")) |
| `fill_guest` | `Err(ERRNO_NOSYS)` ([`src/process/foreign_absent_query.rs:42-44`](../../src/process/foreign_absent_query.rs#L42-L44 "fill_guest")) | the peer data read ([`src/syscall/microkernel/data/read_peer.rs:54`](../../src/syscall/microkernel/data/read_peer.rs#L54 "fill_guest")) |

`sys_foreign_context`, `sys_foreign_signal` and `sys_foreign_interrupt` return `ERRNO_NOSYS` ([`src/process/foreign_absent_query.rs:46-56`](../../src/process/foreign_absent_query.rs#L46-L56 "sys_foreign_context")).

## The family seal

`foreign_absent_seal.rs` stands in for the family seal. No family is ever opened, so none is sealed, measured or read ([`src/process/foreign_absent_seal.rs:17-19`](../../src/process/foreign_absent_seal.rs#L17-L19 "seal")):

- `sys_seal_note`, `sys_seal_read`, `sys_seal_peek` and `sys_seal_drop` return `ERRNO_NOSYS` ([`src/process/foreign_absent_seal.rs:27-41`](../../src/process/foreign_absent_seal.rs#L27-L41 "sys_seal_note")).
- `supervises_live` is false, `holds` is false, `generation` is 0, and `measured` records nothing ([`src/process/foreign_absent_seal.rs:43-59`](../../src/process/foreign_absent_seal.rs#L43-L59 "supervises_live")). The three verify calls still call `measured` after an accepted capsule, the same on every architecture ([`src/syscall/microkernel/capsule_verify/gate.rs:39`](../../src/syscall/microkernel/capsule_verify/gate.rs#L39 "measured"), [`src/syscall/microkernel/local_verify.rs:53`](../../src/syscall/microkernel/local_verify.rs#L53 "measured"), [`src/syscall/microkernel/drive_proof.rs:84`](../../src/syscall/microkernel/drive_proof.rs#L84 "measured")).
- `kind` mounts the x86_64 file of verification kinds by `#[path]`, so `LOCAL` 1, `PUBLISHER` 2, `DRIVE` 4 and `ALL` are the same constants everywhere ([`src/process/foreign_absent_seal.rs:23-25`](../../src/process/foreign_absent_seal.rs#L23-L25 "kind"), [`src/process/foreign/seal/kind.rs:29-37`](../../src/process/foreign/seal/kind.rs#L29-L37 "ALL")).
- `native(nr)` is true when the current pid is a guest, which `is_foreign` never allows here ([`src/process/foreign_absent_seal.rs:61-67`](../../src/process/foreign_absent_seal.rs#L61-L67 "native")). The riscv64 `ecall` dispatch asks it before the capability table and answers `EPERM` when it holds, the rule x86_64 keeps ([`src/arch/riscv64/interrupts/handlers/syscall.rs:28-32`](../../src/arch/riscv64/interrupts/handlers/syscall.rs#L28-L32 "native")).

## Thread redirect

`redirect_absent.rs` is the riscv64 `MkThreadRedirect`: there is no guest register layer to take the context of a tick with, so `sys_thread_redirect` returns `ERRNO_NOSYS`, and `forget_thread` and `forget_process` do nothing ([`src/process/redirect_absent.rs:17-27`](../../src/process/redirect_absent.rs#L17-L27 "sys_thread_redirect")). Exit calls both forget functions on every architecture ([`src/process/exit/forget.rs:30-31`](../../src/process/exit/forget.rs#L30-L31 "forget_thread")).

## Failure behaviour

None of these functions fails in any other way: each answer is a constant, and none reads its arguments. A riscv64 capsule that makes a foreign, peer, seal or redirect call gets -38.

## The process record

`src/process/types.rs` defines `Process`: a pid, a name and an optional shared reference to the process block ([`src/process/types.rs:27-32`](../../src/process/types.rs#L27-L32 "Process")). `process` re-exports it ([`src/process/mod.rs:61`](../../src/process/mod.rs#L61 "Process")).

| Method | Answer |
|---|---|
| `new(pid, name, pcb)` | the record ([`src/process/types.rs:35-38`](../../src/process/types.rs#L35-L38 "new")) |
| `pid`, `name` | the stored fields ([`src/process/types.rs:40-48`](../../src/process/types.rs#L40-L48 "pid")) |
| `state` | the state under the block lock, `Ready` when there is no block ([`src/process/types.rs:50-52`](../../src/process/types.rs#L50-L52 "state")) |
| `priority` | the priority under the block lock, `None` when there is no block ([`src/process/types.rs:54-56`](../../src/process/types.rs#L54-L56 "priority")) |

`enumerate_all_processes` builds one record per block in the process table, the name cloned under its lock ([`src/process/operations_exec.rs:24-33`](../../src/process/operations_exec.rs#L24-L33 "enumerate_all_processes")). Two security walks use it: the kernel stack audit and the shutdown wipe ([`src/security/hardening/memory_sanitization/kernel_stacks.rs:37`](../../src/security/hardening/memory_sanitization/kernel_stacks.rs#L37 "enumerate_all_processes"), [`src/security/hardening/memory_sanitization/shutdown_wipe.rs:42`](../../src/security/hardening/memory_sanitization/shutdown_wipe.rs#L42 "enumerate_all_processes")). A record holds an `Arc` of the block, so the block outlives the walk even if the process is reaped meanwhile.

## Tests

No proof crate under `userland/` mounts these five files. The x86_64 kind constants that `seal::kind` shares are used by `MkFamilyFact`, whose mask check refuses a kind outside `ALL` ([`src/syscall/microkernel/family_fact/mod.rs:72`](../../src/syscall/microkernel/family_fact/mod.rs#L72 "ALL")).
