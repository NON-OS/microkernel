# capsule_hwreport

`capsule_hwreport` is `hwreport`, the hardware report tool
(`docs/hardware/hwreport.md`). It reads the machine and writes one report:
its boot flags, measured ACPI tables, boot census, devices, CPU, TPM maker
and a memory bandwidth bench, and the drivers the boot log names. With no
argument it writes the report to `/home/nonos/hwreport-<build>-<n>.txt`,
`n` chosen so no file is overwritten, and shows the path and the report.
`--print` writes the report to the launcher alone, with no file.
`--with-receipt` writes the receipt to `hwreport-<build>-<n>.receipt`
instead, after a warning that a receipt identifies the machine. With
`--seal` it writes the receipt, the report and the quote of the TPM over
it, to the launcher. With `--send` it hands that receipt to
`nonos.prove.fetch`, and only once the person types the code the kernel
shows on the console. It is `no_std`.

## Role

```text
 the Terminal ── hwreport ──────────────────> /home/nonos/hwreport-<build>-<n>.txt, via vfs
              ├── hwreport --with-receipt ─> /home/nonos/hwreport-<build>-<n>.receipt
              └── hwreport [--print | --seal | --send] ──> report or receipt, to the launcher
                         │ --send
        MkSendConsentAsk │ the kernel shows a code on the console alone
                         │ the person types it: MkSendConsentRedeem, once
                         v
          nonos.prove.fetch (port 5202): RECEIPT chunks, then STATUS
                         │ MkSendConsentTake, by the carrier, not hwreport
                         v
            Nym or Tor (nonos_route_link) to the pinned relay, or NO_RELAY
```

- **Output.** The report or receipt goes to its launcher through
  `MkPrivateWrite`, never to the serial log (`src/out.rs`). A receipt is
  never written to a terminal.
- **The file.** By default the report is written through the vfs client
  of `nonos_app_skeleton` (`src/save.rs`), as other tools write theirs,
  under the first name that is free (`src/pure/save.rs`), each name tried
  with a create-only open so no file is overwritten, and kept on the
  disk when the boot has one. NONOS has one home, `/home/nonos`, the one
  the Terminal and the desktop name; a tool capsule is handed no
  environment to learn another from.
- **Every end named.** Each refusal has its own exit code and words, with
  what the kernel answered (`src/failed.rs`, `src/failed_send.rs`).
- **Sending.** The send digest is `hwreport_seal::digest`. The typed code
  is six digits, read for at most five minutes (`src/typed.rs`,
  `src/pure/code.rs`). The statuses of the carrier are said in words
  (`src/pure/sent.rs`), held to the numbers of the fetch wire in
  `src/carrier.rs`.

## IPC contract

`--send` calls `nonos.prove.fetch` with `MkIpcCallTimeout` in
`nonos_proof_abi::wire::fetch` frames: RECEIPT chunks, answered with the
send digest on the last, then STATUS by that digest until the receipt is
carried or refused. It serves no endpoint of its own.

## Capabilities

hwreport is not yet registered as a Terminal tool, so it has no
`Capsule.mk` and no `CAPSULE_REQUIRED_CAPS` mask yet. When it is, it needs
CoreExec, Memory (the 64 MiB bench buffer), IPC (the carrier and vfs),
FileSystem (the report file) and AttestRead (the quote, MkTpmVendor and
the consent calls). It never holds
Network: the carrier sends, and the kernel refuses MkAttestDoc to a holder
of Network.

## Files

- `src/main.rs`: the entry; the arguments, then the report, seal or send.
- `src/gather.rs`, `src/read/`: what is read from the kernel.
- `src/seal.rs`: the receipt.
- `src/save.rs`, `src/failed_save.rs`: the report file.
- `src/send.rs`, `src/typed.rs`, `src/carrier.rs`: the send path.
- `src/pure/`: the decisions tested on the host in `hwreport_proofs`.
