# The saved kernel context of a thread

`src/process/context` defines `Context`, the execution point the scheduler saves and restores, and `CpuContext`, the entry registers a user task starts from. On x86_64 `Context` is the full general register file saved and restored by naked routines; a restore refuses a non-canonical RIP or RSP and a null RSP before it jumps, and a user resume also refuses a RIP or RSP outside the user half. Part of [Scheduler and SMP](scheduler-and-smp.md).

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    save[Context::save_to] -->|stores registers| ctx[Context]
    ctx -->|validate| restore[Context::restore]
    restore -->|context_restore_asm| kernel[kernel resume]
    restore -->|invalid| fatal[boot::panic::fatal]
    ctx -->|validate_userspace| resume[Context::resume_user]
    resume -->|iretq| user[ring 3]
    resume -->|invalid| segv[SIGSEGV]
    classDef ring0 fill:#e8eef8,stroke:#4a6fa5,color:#1f2328
    classDef ring3 fill:#eef5ea,stroke:#4f7f3a,color:#1f2328
    classDef refused fill:#f8ecec,stroke:#a54f4f,color:#1f2328,stroke-dasharray:4 3
    class save,ctx,restore,kernel,resume ring0
    class user ring3
    class fatal,segv refused
```

## One name per architecture

The module exports one `Context` per build: the `full` module on x86_64, and the arch contexts on aarch64 and riscv64, since each saves what its calling convention needs ([`src/process/context/mod.rs:25-36`](../../src/process/context/mod.rs#L25-L36 "target_arch")). The `full` module sits behind `cfg(target_arch = "x86_64")` because naked functions are emitted whatever the body says ([`src/process/context/mod.rs:21-26`](../../src/process/context/mod.rs#L21-L26 "naked")). `src/sched` re-exports it as `sched::Context` ([`src/sched/mod.rs:32`](../../src/sched/mod.rs#L32 "Context")).

## The x86_64 register file

`Context` is `repr(C)` with the sixteen general registers, then `rip` and `rflags` ([`src/process/context/full/definition.rs:22-41`](../../src/process/context/full/definition.rs#L22-L41 "Context")). The naked routines read and write those fields at fixed offsets: `rdi` at 40, `rsp` at 56, `rip` at 128 and `rflags` at 136 ([`src/process/context/full/restore_asm.rs:44-47`](../../src/process/context/full/restore_asm.rs#L44-L47 "rsp")).

- `save_to` stores every register, the stack pointer as it was before the call, the return address as `rip`, and the flags from `pushfq` ([`src/process/context/full/save.rs:38-64`](../../src/process/context/full/save.rs#L38-L64 "save_to")).
- `for_resume(stack_top, entry)` builds a context with every other register clear and `rflags` 0x202, so the thread runs interruptible ([`src/process/context/full/save.rs:66-77`](../../src/process/context/full/save.rs#L66-L77 "stack_top")).
- A per-CPU flag tells the return of a save from the return of a restore: `restore` sets it and `was_just_restored` reads and clears it ([`src/process/context/full/save.rs:24-34`](../../src/process/context/full/save.rs#L24-L34 "MAX_CPUS"), [`src/process/context/full/save.rs:90-92`](../../src/process/context/full/save.rs#L90-L92 "was_just_restored")). The preemption switch and the yield body check it ([`src/process/scheduler/preemption/switch.rs:45`](../../src/process/scheduler/preemption/switch.rs#L45 "was_just_restored"), [`src/process/scheduler/preemption/yield_body/perform.rs:40`](../../src/process/scheduler/preemption/yield_body/perform.rs#L40 "was_just_restored")).

## Kernel restore

`restore` validates the context and stops the machine on failure, then sanitizes the flags, sets the restored flag and jumps into `context_restore_asm`:

[`src/process/context/full/restore/restore.rs:24-34`](../../src/process/context/full/restore/restore.rs#L24-L34 "restore")
```rust
    pub fn restore(&self) -> ! {
        if let Err(e) = self.validate() {
            crate::sys::serial::println(b"[FATAL] Context restore failed");
            crate::sys::serial::println(e.as_bytes());
            crate::boot::panic::fatal()
        }
        let mut safe_ctx = *self;
        safe_ctx.rflags = Self::sanitize_rflags(safe_ctx.rflags);
        super::super::save::set_restored_flag();
        context_restore_asm(&safe_ctx as *const Context)
    }
```

`validate` refuses a RIP or RSP in the non-canonical hole and a zero RSP ([`src/process/context/full/restore/validate.rs:22-33`](../../src/process/context/full/restore/validate.rs#L22-L33 "validate")); the halves end at 0x0000_7FFF_FFFF_FFFF and start at 0xFFFF_8000_0000_0000 ([`src/process/context/full/restore/consts.rs:21-22`](../../src/process/context/full/restore/consts.rs#L21-L22 "USER_SPACE_MAX")). The flag sanitizer keeps the saved IF, because these resumes run at CPL 0 and a context saved with IF clear must stay so until its own `sti`, `sysret` or `iretq` ([`src/process/context/full/restore/sanitize_rflags.rs:24-33`](../../src/process/context/full/restore/sanitize_rflags.rs#L24-L33 "CPL")). `context_restore_asm` loads every register, switches to the saved stack, pushes `rip` and `rflags`, and ends in `popfq; ret` ([`src/process/context/full/restore_asm.rs:28-52`](../../src/process/context/full/restore_asm.rs#L28-L52 "context_restore_asm")). The x86_64 kernel thread switch ends in it ([`src/arch/x86_64/context/switch/kernel_thread.rs:85`](../../src/arch/x86_64/context/switch/kernel_thread.rs#L85 "restore")).

## User resume

`resume_user` runs `validate_userspace`, which adds that RIP and RSP lie at or below the top of the user half ([`src/process/context/full/restore/validate_userspace.rs:23-32`](../../src/process/context/full/restore/validate_userspace.rs#L23-L32 "validate_userspace")); a context that fails ends the process with `SIGSEGV` ([`src/process/context/full/resume_user.rs:34-37`](../../src/process/context/full/resume_user.rs#L34-L37 "resume_user")). It forces IF on, since the context was captured under `SFMASK` ([`src/process/context/full/resume_user.rs:39-42`](../../src/process/context/full/resume_user.rs#L39-L42 "CPL")), and returns with `iretq` on the pinned user selectors 0x23 and 0x1B, after `swapgs` and the `verw` mitigation ([`src/process/context/full/resume_user.rs:29-30`](../../src/process/context/full/resume_user.rs#L29-L30 "USER_CS"), [`src/process/context/full/resume_user.rs:73-77`](../../src/process/context/full/resume_user.rs#L73-L77 "swapgs")).

## CpuContext

`CpuContext` is a `repr(C)` set of the callee-saved registers, `rip`, `rsp`, `rflags`, `cs` and `ss` ([`src/process/context/cpu_context.rs:19-36`](../../src/process/context/cpu_context.rs#L19-L36 "CpuContext")). `prepare_user_entry` fills the entry point, stack, selectors and flags, with bit 1 of RFLAGS always set ([`src/process/context/cpu_context.rs:57-70`](../../src/process/context/cpu_context.rs#L57-L70 "prepare_user_entry")). `src/process/mod.rs` re-exports it and aliases the module as `nonos_context` ([`src/process/mod.rs:47-48`](../../src/process/mod.rs#L47-L48 "nonos_context")); the userspace task types call it ([`src/process/userspace/types.rs:117`](../../src/process/userspace/types.rs#L117 "prepare_user_entry")).

## Limits

- Only x86_64 builds the `full` module; aarch64 and riscv64 contexts live in their arch trees ([`src/process/context/mod.rs:31-34`](../../src/process/context/mod.rs#L31-L34 "aarch64")).
- A failed kernel restore is fatal to the machine, not to one process ([`src/process/context/full/restore/restore.rs:28`](../../src/process/context/full/restore/restore.rs#L28 "fatal")).

## Check it yourself

```sh
grep -rn "was_just_restored\|ctx.restore()" src --include=*.rs
grep -rn "nonos_context::CpuContext" src --include=*.rs
```
