# Kernel module layers

The modules group into layers. Boot runs once and hands off; the core layer owns the running system; the mechanism layer is what a system call reaches; the platform layer is the one architecture under all of it; and the hardware, data and support layers sit to the side, used from several places.

```mermaid
%%{init: {'theme':'neutral','themeVariables':{'fontSize':'16px'}}}%%
flowchart TB
    subgraph boot["Boot: runs once, then hands off"]
        B_boot["boot"]
        B_entry["entry"]
    end
    subgraph core["Core: owns the running system"]
        C_kcore["kernel_core"]
        C_proc["process"]
        C_sched["sched"]
        C_smp["smp"]
        C_ctx["context"]
        C_user["userspace"]
        C_svc["services"]
    end
    subgraph mech["Mechanisms: what a syscall reaches"]
        M_sys["syscall"]
        M_cap["capabilities"]
        M_ipc["ipc"]
        M_mem["memory"]
        M_ucopy["usercopy"]
        M_int["interrupts"]
    end
    subgraph hw["Hardware"]
        H_hw["hardware"]
        H_bus["bus"]
        H_drv["drivers"]
    end
    subgraph data["Security and data"]
        D_sec["security"]
        D_crypto["crypto"]
        D_fs["fs"]
        D_elf["elf"]
    end
    subgraph plat["Platform: the one release architecture"]
        P_arch["arch (x86_64)"]
    end
    subgraph sup["Support"]
        S_sys["sys"]
        S_time["time"]
        S_log["log"]
    end

    boot --> core
    core --> mech
    mech --> plat
    hw --> plat
    core --> hw
    core --> data
    mech --> data
```

Read it as "rests on": boot rests on the core to start it, the core rests on the mechanisms, and the mechanisms rest on the one architecture.

## See also

- [Source map](README.md): every module and its page.
- [Module dependencies](module-dependencies.md): who calls whom across these layers.
