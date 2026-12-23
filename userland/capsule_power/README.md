# capsule_power

## Role

`capsule_power` is the userland power-management service. It exposes
reboot and shutdown to other capsules via IPC. Reboot lands real on
every x86 box (ACPI reset register if the FADT offers one, 8042
pulse, both again, port 0xCF9, triple fault as last resort). Shutdown
enters ACPI S5 with the SLP_TYPa/b read from the constant `\_S5`
package in the DSDT or an SSDT (PM1a/PM1b control, or the sleep control
register on hardware-reduced platforms). A firmware whose `\_S5` is not
a constant package (it would need an AML interpreter to evaluate) or has
no PM1 control block cannot be powered off; the kernel then says so on
serial (`[POWER] the firmware did not enter S5`), says on serial and on the
screen that it is safe to switch off, once the wipe has finished, and parks
the CPU. The page is
[System apps and services](../../docs/using/apps.md).

The kernel spawns it before the drivers (`src/userspace/capsule_power`,
`spawn_plan/platform_acpi.rs`) and registers its second name, `power.off`,
beside `power`: the request of the desktop shell for the wiped power-off. It is
the one owner of that name, and the shell its one sender.

```text
desktop shell (alone: HELD, and the sender checked here)
    |
    | power.off POFF, or OP_REBOOT / OP_SHUTDOWN on power
    v
capsule_power -> mk_admin_reboot / mk_admin_shutdown
    |
    v
kernel admin_ops dispatcher
    |
    v
security::zerostate::terminate()  (leave, stop, wipe)
    |
    v
arch::power::enter()
    reboot_from()       (ACPI, 8042, ACPI, 8042, 0xCF9, triple fault)
    shutdown_prepared() (S5 from the \_S5 package)
```

## Microkernel contract

- `MkIpcRecvFrom` on port `4448` reads `power` and `power.off` (port `4446`)
  requests, one inbox, and the pid of the sender; `MkServiceLookup` and
  `MkThreadGroup` say whether the process of that pid is `desktop_shell`.
- `MkIpcReply` returns each status.
- `AdminReboot` syscall invokes the kernel reboot path.
- `MkIpcCall` to `capsule_acpi` on port `4530`, PREPARE_SLEEP (5, state 5),
  before every shutdown, bounded at 3 s: the firmware `_TTS(5)` and
  `_PTS(5)` run and `\_S5` is evaluated by the AML interpreter, and the
  kernel takes its SLP_TYP values. On a laptop whose `\_S5` is a method,
  which the constant reader of the kernel cannot read, this is what lets it
  power off. When `capsule_acpi` is not running the call times out and the
  values of the constant reader stand.
- `AdminShutdown` syscall invokes the kernel shutdown path. It does not
  return: the machine powers off, or parks when S5 is unavailable, with
  that line on serial. A disk driver absent, stuck or dying costs at most
  its own budget of the leave phase, then the way out goes on.
- `MkTimeMillis` reads the wall clock to track last-request timestamps.

## Interface contract

| Op | Value | Purpose |
|---|---|---|
| `OP_HEALTHCHECK` | 0x0001 | liveness ping |
| `OP_REBOOT` | 0x0002 | invoke `AdminReboot`; the system reboots |
| `OP_SHUTDOWN` | 0x0003 | prepare firmware through `capsule_acpi`, then invoke `AdminShutdown`; the system powers off |
| `power.off` POFF | op 1 | the shell confirmed power-off, G-53 frame (`capsule_acpi/src/power/off/wire.rs`): as `OP_SHUTDOWN`; only a refusal is answered |

Shutdown and `power.off` run for the desktop shell process alone, reboot
for the shell and the two installers, `app.install` and `tool.install`,
whose last step it is and which hold no PowerControl of their own (S-14,
`off/rule.rs`); anyone else gets EPERM, a malformed `power.off` EINVAL.

The rest is in two parts: [authority and lifecycle](docs/authority-and-lifecycle.md)
and [wire, state and release](docs/wire-and-release.md).
