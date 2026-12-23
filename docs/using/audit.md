# The exposure map: `audit`

`audit` answers one question about a running machine: which capsule can reach
the network, storage or devices right now, and on whose signature. It is a
Terminal built-in ([run.rs:30](../../userland/capsule_terminal/src/command/builtin/audit/run.rs#L29 "run")).

Every word it prints comes from the kernel, not from what any capsule says of
itself: the process table (`MkProcStat`) for names, and the attestation registry
(`MkAttestEntries`) for each capsule capability mask and signer ([join.rs:17](../../userland/capsule_terminal/src/command/builtin/audit/join.rs#L17-L18 "MkProcStat")), the same
entries `receipt` lists and a TPM-signed attestation folds.

## Reading the table

The ACPI capsule row on a standard image, as its spawn site requests it
([spawn.rs:58](../../src/userspace/capsule_acpi/spawn.rs#L58 "requested_caps")); its pid differs per boot:

```
audit v2
  pid  name                  network  storage  devices* launch   signed by  capabilities
  ---  --------------------  -------  -------  -------- ------   ---------  ------------
    7  acpi                  no       no       YES      no       vendor     IPC, Memory, Debug, DeviceEnum, Driver, Irq, AcpiOwner, PowerControl
```

- `network`: `YES` when the capsule holds `Network` ([reach.rs:39](../../userland/capsule_terminal/src/command/builtin/audit/reach.rs#L39 "Network")), the only capability the
  kernel lets open a socket.
- `storage`: `YES` when it holds `FileSystem`, `StoreWrite` or `StreamImport` ([reach.rs:43](../../userland/capsule_terminal/src/command/builtin/audit/reach.rs#L43 "FileSystem")).
- `devices*`: `YES` when it holds `Driver`, `Mmio`, `Irq`, `Dma` or `Pio` ([reach.rs:48](../../userland/capsule_terminal/src/command/builtin/audit/reach.rs#L48 "Driver")). This
  column is capability bits, what the kernel would let the capsule claim, not
  devices it has claimed now. Live DMA, MMIO and IRQ grants come in a later
  release.
- `launch`: `YES` when it holds `SpawnWindow` ([reach.rs:53](../../userland/capsule_terminal/src/command/builtin/audit/reach.rs#L53 "SpawnWindow")), the one right the kernel
  accepts for starting a capsule whose manifest grants more than the starter
  holds ([bound.rs:38](../../src/kernel_core/process_spawn/capsule_spawn/from_vfs/load/bound.rs#L38 "SpawnWindow")).
  `SpawnBroker` does not open it.
- `Admin`, `Hardware` and `DeviceEnum` open none of the four: the kernel
  checks take their own capability ([reach.rs:21](../../userland/capsule_terminal/src/command/builtin/audit/reach.rs#L21 "Admin")).
- `signed by`: who signed the ceiling the kernel recorded when the spawn gate
  admitted the capsule: `vendor`, `publisher`, or `developer` for a key enrolled
  on this machine ([own.rs:41](../../userland/capsule_terminal/src/command/builtin/receipt/own.rs#L41-L43 "vendor")).
- A process the registry does not list reads `not in the kernel registry: no
  signed ceiling recorded` ([agent.rs:37](../../userland/capsule_terminal/src/command/builtin/audit/agent.rs#L37 "no signed ceiling recorded")), and its reach is not counted.
- `; debug withheld (holds InputSource)` after the capabilities: the kernel
  spawn gate withheld the `Debug` its manifest offered, because it holds
  `InputSource`, `Keyring`, `DeviceSecret`, `InputConsumer` or `Enrol` and this
  is not the dev image ([withheld.rs:29](../../userland/capsule_terminal/src/command/builtin/audit/withheld.rs#L29 "InputSource")). The missing bit belongs to the gate, not a change to the signed
  manifest. The process table says so (`MkProcStat` `flags`, bit 0, [read.rs:40](../../userland/capsule_terminal/src/command/builtin/audit/read.rs#L40 "PROC_FLAG_DEBUG_WITHHELD")), and
  `receipt` prints the same note.

Under the table, one line per column counts the capsules that reach it, of those
with a signed ceiling, and one line counts the processes without one.

A name the kernel holds that is not plain printable ASCII is shown with `?` in
place of each other byte, so no capsule can move the cursor or forge a row with
its name ([format.rs:61](../../userland/capsule_terminal/src/command/builtin/audit/format.rs#L65 "printable")).

## One capsule: `audit --agent <name>`

The same capsule; the measurement is the first six bytes of its own, in hex:

```
audit v2
acpi, pid 7
  authority  the ceiling of its signed manifest, signed by vendor, measurement <12 hex digits>
  network    no
  storage    no
  devices*   YES, through Driver, Irq
  launch     no
  holds      IPC, Memory, Debug, DeviceEnum, Driver, Irq, AcpiOwner, PowerControl
```

Each area names the capabilities that open it ([agent.rs:50](../../userland/capsule_terminal/src/command/builtin/audit/agent.rs#L50 "YES, through")). A capsule whose `Debug` the
kernel withheld has one more line, `debug      withheld by the kernel, as it
holds <capabilities>` ([agent.rs:58](../../userland/capsule_terminal/src/command/builtin/audit/agent.rs#L58 "withheld by the kernel")). A name running more than once gets one block per pid.

## The v2 format

The first line is always `audit v2` ([format.rs:24](../../userland/capsule_terminal/src/command/builtin/audit/format.rs#L24 "FORMAT")) (v1, without the `launch` column, was
never released). A script that reads the table should check
it and refuse any other. In v2:

- the columns of the heading ([format.rs:28](../../userland/capsule_terminal/src/command/builtin/audit/format.rs#L28 "HEADING")) start at character 2 (`pid`), 7 (`name`), 29
  (`network`), 38 (`storage`), 47 (`devices*`), 56 (`launch`), 65 (`signed
  by`) and 76 (`capabilities`); `pid` is right-aligned in five places; a name longer than 20
  characters is cut;
- a reach cell is `YES` or `no`; capabilities are the kernel names, joined by
  `, `, in bit order, and a bit this build has no name for prints as `unknown
  bit N`, never dropped (so do `receipt` and `capsules`; [names.rs:31](../../userland/capsule_terminal/src/command/builtin/audit/names.rs#L31 "unknown bit"));
- a row the gate withheld `Debug` from ends `; debug withheld (holds <names>)`;
- the agent block is a `<name>, pid <pid>` line, then the `authority`,
  `network`, `storage`, `devices*`, `launch` and `holds` lines, and `debug` when withheld,
  two spaces in, the value at character 13.

A change to any of these is v3.

On the screen a list of capabilities that does not fit its row goes on under
the first one, broken after a comma and never inside a name. Written to a pipe
or a file, each capsule stays one line. `receipt` and `capsules` do the same.

## When it refuses

| Line | Why |
|---|---|
| `usage: audit [--agent <name>]` ([format.rs:25](../../userland/capsule_terminal/src/command/builtin/audit/format.rs#L25 "USAGE")) | `--agent` without a name, or with more than one word |
| `audit: unexpected <word>; usage: ...` ([format.rs:49](../../userland/capsule_terminal/src/command/builtin/audit/format.rs#L53 "unexpected")) | any other word after `audit` |
| `audit: the kernel did not hand over its registry` ([read.rs:30](../../userland/capsule_terminal/src/command/builtin/audit/read.rs#L30 "did not hand over")) | `MkAttestEntries` refused |
| `audit: the kernel did not hand over its process table` ([read.rs:33](../../userland/capsule_terminal/src/command/builtin/audit/read.rs#L33 "process table")) | `MkProcStat` answered nothing |
| `audit: the registry of the kernel is not whole entries; refused` ([read.rs:43](../../userland/capsule_terminal/src/command/builtin/audit/read.rs#L43 "not whole entries")) | the length of the registry is not a multiple of its 45-byte entry ([join.rs:24](../../userland/capsule_terminal/src/command/builtin/audit/join.rs#L24 "ENTRY_LEN")), so this build and the kernel disagree |
| `audit: no running capsule has that name; ...` ([run.rs:43](../../userland/capsule_terminal/src/command/builtin/audit/run.rs#L42 "no running capsule")) | `--agent` named no running process |

## What it does not show

- Reach through another capsule: a capsule without `Network` may still ask one
  that has it over IPC. `audit` shows what each capsule can do itself.
- Live device grants (see `devices*` above).

## How this is checked

`exposure_proofs` ([lib.rs:19](../../userland/exposure_proofs/src/lib.rs#L19 "included by path")) runs the shipping sources on the host: every verdict against
the capability bits of the kernel itself, the join over seeded and hostile tables
(registries of any length, names of any bytes), the v2 heading and refusals, and
the About and attest holder checks ([What a running machine shows about
itself](../security/checking-the-claims-what-a-running.md)).
