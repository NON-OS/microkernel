# Module dependencies

The layers say which modules sit where; this says who calls whom. Every edge below is a real call path confirmed in the source while this section was written: the direction is "calls into". It is the trunk, not every edge: the full set for one module is on that module page.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart LR
    nonos_main["nonos_main (_start)"] --> boot
    nonos_main --> entry
    nonos_main --> kernel_core
    boot --> kernel_core
    kernel_core --> process
    kernel_core --> memory
    kernel_core --> security
    kernel_core --> userspace
    kernel_core --> smp
    arch -->|syscall_handler| syscall
    arch -->|unknown number| process
    syscall --> capabilities
    syscall --> ipc
    syscall --> usercopy
    syscall --> hardware
    syscall --> process
    usercopy --> memory
    memory --> arch
    process -->|teardown| hardware
    process --> memory
    interrupts -->|timer: preempt / exit| process
    smp -->|IPI gates| interrupts
    smp --> interrupts
    hardware --> memory
    hardware --> bus
    hardware --> capabilities
    hardware --> security
    bus --> arch
    crypto --> drivers
    drivers --> bus
    capabilities --> crypto
    security --> crypto
    security --> elf
    fs --> crypto
    fs --> security
    elf --> memory
    ipc --> crypto
    userspace --> services
    userspace --> elf
    services --> capabilities
    log --> sys
    sys --> arch
    time --> arch
```

Three things to read out of it. [crypto](crypto.md) is a sink: [security](security.md), [capabilities](capabilities.md), [fs](fs.md) and [ipc](ipc.md) all call into it, and it calls almost nothing back. [arch](arch.md) is the other sink, where the mechanisms and the hardware layer bottom out. And the broker in [hardware](hardware.md) is the one place a device is reached, with the IOMMU in [memory](memory.md) confining it.

## See also

- [Source map](README.md): every module and its page.
- [Kernel module layers](module-layers.md): where each module sits.
